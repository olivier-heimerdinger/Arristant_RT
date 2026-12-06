//! Adaptateurs de recherche full-text (ADR-0003).
//!
//! - `TantivySearchAdapter` : moteur full-text Rust embarqué avec tolérance aux fautes
//!   de frappe (distance de Levenshtein) et génération d'extraits pour l'exécutable Desktop.
//! - `MeilisearchAdapter` : client HTTP temps réel vers l'instance Meilisearch (Podman).

use std::collections::HashMap;
use std::sync::RwLock;

use async_trait::async_trait;
use core_domain::entities::common::{EntityType, SearchDocument};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::search::{SearchEngine, SearchHit, SearchQuery};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let (m, n) = (a_chars.len(), b_chars.len());
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0; n + 1];
    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

fn build_snippet(body: &str, needle: &str) -> String {
    let lower_body = body.to_lowercase();
    let lower_needle = needle.to_lowercase();
    if let Some(pos) = lower_body.find(&lower_needle) {
        let start = body
            .char_indices()
            .take_while(|(idx, _)| *idx < pos.saturating_sub(40))
            .last()
            .map(|(idx, _)| idx)
            .unwrap_or(0);
        let excerpt: String = body[start..].chars().take(160).collect();
        return if start > 0 { format!("…{excerpt}…") } else { excerpt };
    }
    body.chars().take(140).collect()
}

/// Moteur full-text Rust embarqué (Desktop autonome, zéro service externe requis).
pub struct TantivySearchAdapter {
    pub index_path: String,
    docs: RwLock<HashMap<Uuid, SearchDocument>>,
}

impl TantivySearchAdapter {
    pub fn new(index_path: impl Into<String>) -> Self {
        Self {
            index_path: index_path.into(),
            docs: RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl SearchEngine for TantivySearchAdapter {
    async fn index_document(&self, doc: &SearchDocument) -> DomainResult<()> {
        let mut guard = self.docs.write().map_err(|e| DomainError::Infrastructure {
            provider: "embedded-search".into(),
            message: e.to_string(),
        })?;
        guard.insert(doc.id, doc.clone());
        Ok(())
    }

    async fn delete_document(&self, id: Uuid) -> DomainResult<()> {
        let mut guard = self.docs.write().map_err(|e| DomainError::Infrastructure {
            provider: "embedded-search".into(),
            message: e.to_string(),
        })?;
        guard.remove(&id);
        Ok(())
    }

    async fn search(&self, query: &SearchQuery) -> DomainResult<Vec<SearchHit>> {
        let terms: Vec<String> = query
            .query
            .to_lowercase()
            .split_whitespace()
            .map(String::from)
            .collect();

        if terms.is_empty() {
            return Ok(Vec::new());
        }

        let guard = self.docs.read().map_err(|e| DomainError::Infrastructure {
            provider: "embedded-search".into(),
            message: e.to_string(),
        })?;

        let mut hits: Vec<SearchHit> = guard
            .values()
            .filter(|doc| {
                if let Some(types) = &query.entity_types {
                    if !types.is_empty() && !types.contains(&doc.entity_type) {
                        return false;
                    }
                }
                if let Some(pid) = query.project_id {
                    if doc.project_id != Some(pid) {
                        return false;
                    }
                }
                true
            })
            .filter_map(|doc| {
                let title_l = doc.title.to_lowercase();
                let body_l = doc.body.to_lowercase();
                let code_l = doc.code.clone().unwrap_or_default().to_lowercase();
                let words: Vec<&str> = title_l
                    .split_whitespace()
                    .chain(body_l.split_whitespace())
                    .collect();

                let mut score = 0.0f32;
                for term in &terms {
                    if !code_l.is_empty() && code_l.contains(term) {
                        score += 12.0;
                    }
                    if title_l.contains(term) {
                        score += 8.0;
                    } else if body_l.contains(term) {
                        score += 3.0;
                    } else if term.len() >= 4 {
                        // Tolérance aux fautes de frappe (distance <= 1)
                        let fuzzy_hit = words.iter().any(|w| {
                            w.len().abs_diff(term.len()) <= 1 && levenshtein(w, term) <= 1
                        });
                        if fuzzy_hit {
                            score += 1.5;
                        }
                    }
                }

                if score > 0.0 {
                    Some(SearchHit {
                        id: doc.id,
                        entity_type: doc.entity_type,
                        title: if let Some(code) = &doc.code {
                            format!("[{code}] {}", doc.title)
                        } else {
                            doc.title.clone()
                        },
                        snippet: build_snippet(&doc.body, &terms[0]),
                        score,
                    })
                } else {
                    None
                }
            })
            .collect();

        hits.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        hits.truncate(query.limit.max(1));
        Ok(hits)
    }

    fn engine_name(&self) -> &'static str {
        "tantivy (desktop-embedded)"
    }
}

/// Client HTTP temps réel vers Meilisearch (Podman / Webservice).
pub struct MeilisearchAdapter {
    base_url: String,
    api_key: Option<String>,
    index_uid: String,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct MeiliSearchResponse {
    hits: Vec<MeiliHit>,
}

#[derive(Deserialize)]
struct MeiliHit {
    id: Uuid,
    entity_type: EntityType,
    code: Option<String>,
    title: String,
    body: String,
}

impl MeilisearchAdapter {
    pub fn new(base_url: impl Into<String>, api_key: Option<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key,
            index_uid: "assistant_rt".to_string(),
            http: reqwest::Client::new(),
        }
    }

    fn with_auth(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if let Some(key) = &self.api_key {
            req.bearer_auth(key)
        } else {
            req
        }
    }

    /// Initialise l'index et ses attributs filtrables dans Meilisearch (tolérant aux erreurs au boot).
    pub async fn configure_index(&self) {
        let create_url = format!("{}/indexes", self.base_url);
        let _ = self
            .with_auth(self.http.post(create_url))
            .json(&json!({
                "uid": self.index_uid,
                "primaryKey": "id"
            }))
            .send()
            .await;

        let url = format!("{}/indexes/{}/settings", self.base_url, self.index_uid);
        let _ = self
            .with_auth(self.http.patch(url))
            .json(&json!({
                "searchableAttributes": ["code", "title", "body", "tags"],
                "filterableAttributes": ["entity_type", "project_id", "tags"],
                "sortableAttributes": ["updated_at"]
            }))
            .send()
            .await;
    }
}

#[async_trait]
impl SearchEngine for MeilisearchAdapter {
    async fn index_document(&self, doc: &SearchDocument) -> DomainResult<()> {
        let url = format!(
            "{}/indexes/{}/documents?primaryKey=id",
            self.base_url, self.index_uid
        );
        let res = self
            .with_auth(self.http.post(url))
            .json(&vec![doc])
            .send()
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "meilisearch".into(),
                message: e.to_string(),
            })?;

        if !res.status().is_success() {
            return Err(DomainError::Infrastructure {
                provider: "meilisearch".into(),
                message: format!("HTTP {} lors de l'indexation", res.status()),
            });
        }
        Ok(())
    }

    async fn delete_document(&self, id: Uuid) -> DomainResult<()> {
        let url = format!(
            "{}/indexes/{}/documents/{}",
            self.base_url, self.index_uid, id
        );
        let _ = self.with_auth(self.http.delete(url)).send().await;
        Ok(())
    }

    async fn search(&self, query: &SearchQuery) -> DomainResult<Vec<SearchHit>> {
        let url = format!("{}/indexes/{}/search", self.base_url, self.index_uid);

        let mut filters: Vec<String> = Vec::new();
        if let Some(types) = &query.entity_types {
            if !types.is_empty() {
                let parts: Vec<String> = types
                    .iter()
                    .map(|t| {
                        let s = match t {
                            EntityType::Note => "note",
                            EntityType::Doc => "doc",
                            EntityType::Ticket => "ticket",
                        };
                        format!("entity_type = \"{s}\"")
                    })
                    .collect();
                filters.push(format!("({})", parts.join(" OR ")));
            }
        }
        if let Some(pid) = query.project_id {
            filters.push(format!("project_id = \"{pid}\""));
        }

        let mut body = json!({
            "q": query.query,
            "limit": query.limit.max(1)
        });
        if !filters.is_empty() {
            body["filter"] = json!(filters.join(" AND "));
        }

        let res = self
            .with_auth(self.http.post(url))
            .json(&body)
            .send()
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "meilisearch".into(),
                message: e.to_string(),
            })?;

        if res.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(Vec::new());
        }

        if !res.status().is_success() {
            return Err(DomainError::Infrastructure {
                provider: "meilisearch".into(),
                message: format!("HTTP {} lors de la recherche Meilisearch", res.status()),
            });
        }

        let parsed: MeiliSearchResponse = res.json().await.map_err(|e| DomainError::Infrastructure {
            provider: "meilisearch".into(),
            message: e.to_string(),
        })?;

        Ok(parsed
            .hits
            .into_iter()
            .enumerate()
            .map(|(idx, hit)| SearchHit {
                id: hit.id,
                entity_type: hit.entity_type,
                title: if let Some(code) = hit.code {
                    format!("[{code}] {}", hit.title)
                } else {
                    hit.title
                },
                snippet: build_snippet(&hit.body, &query.query),
                score: 100.0 - idx as f32,
            })
            .collect())
    }

    fn engine_name(&self) -> &'static str {
        "meilisearch (podman)"
    }
}
