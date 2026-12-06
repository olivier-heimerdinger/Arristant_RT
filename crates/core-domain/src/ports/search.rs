use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::common::{EntityType, SearchDocument};
use crate::error::DomainResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub entity_types: Option<Vec<EntityType>>,
    pub project_id: Option<Uuid>,
    pub limit: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: Uuid,
    pub entity_type: EntityType,
    pub title: String,
    pub snippet: String,
    pub score: f32,
}

/// Port de recherche full-text (implémenté par Tantivy en Desktop et Meilisearch en Webservice).
#[async_trait]
pub trait SearchEngine: Send + Sync {
    async fn index_document(&self, doc: &SearchDocument) -> DomainResult<()>;
    async fn delete_document(&self, id: Uuid) -> DomainResult<()>;
    async fn search(&self, query: &SearchQuery) -> DomainResult<Vec<SearchHit>>;
    fn engine_name(&self) -> &'static str;
}
