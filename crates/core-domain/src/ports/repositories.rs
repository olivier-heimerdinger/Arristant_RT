use async_trait::async_trait;
use uuid::Uuid;

use crate::entities::file::StoredFile;
use crate::entities::folder::Folder;
use crate::entities::note::{Notebook, Page, PageRevision, Section};
use crate::entities::project::Project;
use crate::entities::ticket::{KanbanColumn, TaskDependency, Ticket, TimeEntry};
use crate::entities::workspace::Workspace;
use crate::error::DomainResult;

/// Port de persistance des fichiers stockés (table `attachments`, SQLite & PostgreSQL).
#[async_trait]
pub trait FileRepository: Send + Sync {
    async fn list_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<StoredFile>>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<StoredFile>>;
    async fn create(&self, file: &StoredFile) -> DomainResult<StoredFile>;
    async fn update(&self, file: &StoredFile) -> DomainResult<StoredFile>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
}

/// Port de persistance des dossiers hiérarchiques (SQLite & PostgreSQL).
#[async_trait]
pub trait FolderRepository: Send + Sync {
    async fn list_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<Folder>>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Folder>>;
    async fn create(&self, folder: &Folder) -> DomainResult<Folder>;
    async fn update(&self, folder: &Folder) -> DomainResult<Folder>;
    async fn soft_delete(&self, id: Uuid) -> DomainResult<()>;
}

/// Port de persistance des espaces de travail (Principal & Invités).
#[async_trait]
pub trait WorkspaceRepository: Send + Sync {
    async fn list_for_owner(&self, owner_username: &str, include_all: bool) -> DomainResult<Vec<Workspace>>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Workspace>>;
    async fn find_by_slug(&self, slug: &str) -> DomainResult<Option<Workspace>>;
    async fn create(&self, workspace: &Workspace) -> DomainResult<Workspace>;
}

/// Port de persistance des projets (implémenté par SQLite et PostgreSQL).
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn create(&self, project: &Project) -> DomainResult<Project>;
    async fn list(&self) -> DomainResult<Vec<Project>>;
    async fn list_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<Project>> {
        Ok(self
            .list()
            .await?
            .into_iter()
            .filter(|p| p.workspace_id == workspace_id)
            .collect())
    }
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>>;
    async fn find_by_key(&self, key: &str) -> DomainResult<Option<Project>>;
    async fn update(&self, project: &Project) -> DomainResult<Project>;
    async fn soft_delete(&self, id: Uuid) -> DomainResult<()>;
    fn engine_name(&self) -> &'static str;
}

/// Port de persistance des Notes (Carnets -> Sections -> Pages/Sous-pages + Révisions).
#[async_trait]
pub trait NoteRepository: Send + Sync {
    async fn create_notebook(&self, notebook: &Notebook) -> DomainResult<Notebook>;
    async fn list_notebooks(&self) -> DomainResult<Vec<Notebook>>;
    async fn list_notebooks_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<Notebook>> {
        Ok(self
            .list_notebooks()
            .await?
            .into_iter()
            .filter(|n| n.workspace_id == workspace_id)
            .collect())
    }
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

/// Port de persistance du Ticketing, du Kanban et du suivi des temps (SQLite & PostgreSQL).
#[async_trait]
pub trait TicketRepository: Send + Sync {
    async fn list_columns(&self, project_id: Uuid) -> DomainResult<Vec<KanbanColumn>>;
    async fn create_column(&self, column: &KanbanColumn) -> DomainResult<KanbanColumn>;

    async fn list_tickets(&self, project_id: Uuid) -> DomainResult<Vec<Ticket>>;
    async fn list_archived_tickets(&self, project_id: Uuid) -> DomainResult<Vec<Ticket>>;
    async fn find_ticket(&self, id: Uuid) -> DomainResult<Option<Ticket>>;
    async fn count_project_tickets(&self, project_id: Uuid) -> DomainResult<i64>;
    async fn create_ticket(&self, ticket: &Ticket) -> DomainResult<Ticket>;
    async fn update_ticket(&self, ticket: &Ticket) -> DomainResult<Ticket>;
    async fn soft_delete_ticket(&self, id: Uuid) -> DomainResult<()>;
    async fn restore_ticket(&self, id: Uuid) -> DomainResult<()>;

    async fn create_time_entry(&self, entry: &TimeEntry) -> DomainResult<TimeEntry>;
    async fn list_time_entries(&self, ticket_id: Uuid) -> DomainResult<Vec<TimeEntry>>;

    async fn list_dependencies(&self, project_id: Uuid) -> DomainResult<Vec<TaskDependency>>;
    async fn create_dependency(&self, dep: &TaskDependency) -> DomainResult<TaskDependency>;
    async fn delete_dependency(&self, id: Uuid) -> DomainResult<()>;
}
