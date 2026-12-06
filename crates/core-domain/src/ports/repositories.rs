use async_trait::async_trait;
use uuid::Uuid;

use crate::entities::project::Project;
use crate::error::DomainResult;

/// Port de persistance des projets (implémenté par SQLite et PostgreSQL).
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn create(&self, project: &Project) -> DomainResult<Project>;
    async fn list(&self) -> DomainResult<Vec<Project>>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>>;
    async fn find_by_key(&self, key: &str) -> DomainResult<Option<Project>>;
    async fn soft_delete(&self, id: Uuid) -> DomainResult<()>;
    fn engine_name(&self) -> &'static str;
}
