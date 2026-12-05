//! Adaptateurs de recherche full-text (ADR-0003).
//!
//! - `TantivySearchAdapter` : moteur embarqué Rust pour l'exécutable Desktop (implémentation complète Sprint 4).
//! - `MeilisearchAdapter` : client HTTP pour le mode Webservice / Podman (implémentation complète Sprint 4).

use async_trait::async_trait;
use core_domain::entities::common::SearchDocument;
use core_domain::error::DomainResult;
use core_domain::ports::search::{SearchEngine, SearchHit, SearchQuery};
use uuid::Uuid;

pub struct TantivySearchAdapter {
    pub index_path: String,
}

impl TantivySearchAdapter {
    pub fn new(index_path: impl Into<String>) -> Self {
        Self {
            index_path: index_path.into(),
        }
    }
}

#[async_trait]
impl SearchEngine for TantivySearchAdapter {
    async fn index_document(&self, _doc: &SearchDocument) -> DomainResult<()> {
        Ok(())
    }

    async fn delete_document(&self, _id: Uuid) -> DomainResult<()> {
        Ok(())
    }

    async fn search(&self, _query: &SearchQuery) -> DomainResult<Vec<SearchHit>> {
        Ok(Vec::new())
    }

    fn engine_name(&self) -> &'static str {
        "tantivy (desktop-embedded)"
    }
}

pub struct MeilisearchAdapter {
    pub base_url: String,
}

impl MeilisearchAdapter {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl SearchEngine for MeilisearchAdapter {
    async fn index_document(&self, _doc: &SearchDocument) -> DomainResult<()> {
        Ok(())
    }

    async fn delete_document(&self, _id: Uuid) -> DomainResult<()> {
        Ok(())
    }

    async fn search(&self, _query: &SearchQuery) -> DomainResult<Vec<SearchHit>> {
        Ok(Vec::new())
    }

    fn engine_name(&self) -> &'static str {
        "meilisearch (podman)"
    }
}
