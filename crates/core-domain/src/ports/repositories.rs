use async_trait::async_trait;
use uuid::Uuid;

use crate::entities::note::{Notebook, Page, PageRevision, Section};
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

/// Port de persistance des Notes (Carnets -> Sections -> Pages/Sous-pages + Révisions).
#[async_trait]
pub trait NoteRepository: Send + Sync {
    async fn create_notebook(&self, notebook: &Notebook) -> DomainResult<Notebook>;
    async fn list_notebooks(&self) -> DomainResult<Vec<Notebook>>;
    async fn soft_delete_notebook(&self, id: Uuid) -> DomainResult<()>;

    async fn create_section(&self, section: &Section) -> DomainResult<Section>;
    async fn list_sections(&self, notebook_id: Uuid) -> DomainResult<Vec<Section>>;
    async fn soft_delete_section(&self, id: Uuid) -> DomainResult<()>;

    async fn create_page(&self, page: &Page) -> DomainResult<Page>;
    async fn list_pages(&self, section_id: Uuid) -> DomainResult<Vec<Page>>;
    async fn find_page(&self, id: Uuid) -> DomainResult<Option<Page>>;
    async fn update_page(&self, page: &Page) -> DomainResult<Page>;
    async fn soft_delete_page(&self, id: Uuid) -> DomainResult<()>;

    async fn create_revision(&self, revision: &PageRevision) -> DomainResult<PageRevision>;
    async fn list_revisions(&self, page_id: Uuid) -> DomainResult<Vec<PageRevision>>;
}
