//! Adaptateur de persistance duale : SQLite (Desktop) et PostgreSQL (Webservice).

pub mod postgres_file_repo;
pub mod postgres_folder_repo;
pub mod postgres_note_repo;
pub mod postgres_repo;
pub mod postgres_ticket_repo;
pub mod postgres_workspace_repo;
pub mod sqlite_file_repo;
pub mod sqlite_folder_repo;
pub mod sqlite_note_repo;
pub mod sqlite_repo;
pub mod sqlite_ticket_repo;
pub mod sqlite_workspace_repo;

use std::sync::Arc;

use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::{
    FileRepository, FolderRepository, NoteRepository, ProjectRepository, TicketRepository,
    WorkspaceRepository,
};

pub struct DatabaseRepositories {
    pub workspaces: Arc<dyn WorkspaceRepository>,
    pub folders: Arc<dyn FolderRepository>,
    pub files: Arc<dyn FileRepository>,
    pub projects: Arc<dyn ProjectRepository>,
    pub notes: Arc<dyn NoteRepository>,
    pub tickets: Arc<dyn TicketRepository>,
    pub engine_name: &'static str,
}

/// Connecte SQLite ou PostgreSQL selon `DATABASE_URL` et retourne tous les repositories.
pub async fn connect_repositories(database_url: &str) -> DomainResult<DatabaseRepositories> {
    if database_url.starts_with("postgres://") || database_url.starts_with("postgresql://") {
        let project_repo = postgres_repo::PostgresProjectRepository::connect(database_url).await?;
        let pool = project_repo.pool().clone();
        Ok(DatabaseRepositories {
            workspaces: Arc::new(postgres_workspace_repo::PostgresWorkspaceRepository::new(pool.clone())),
            folders: Arc::new(postgres_folder_repo::PostgresFolderRepository::new(pool.clone())),
            files: Arc::new(postgres_file_repo::PostgresFileRepository::new(pool.clone())),
            projects: Arc::new(project_repo),
            notes: Arc::new(postgres_note_repo::PostgresNoteRepository::new(pool.clone())),
            tickets: Arc::new(postgres_ticket_repo::PostgresTicketRepository::new(pool)),
            engine_name: "postgres",
        })
    } else if database_url.starts_with("sqlite:") {
        let project_repo = sqlite_repo::SqliteProjectRepository::connect(database_url).await?;
        let pool = project_repo.pool().clone();
        Ok(DatabaseRepositories {
            workspaces: Arc::new(sqlite_workspace_repo::SqliteWorkspaceRepository::new(pool.clone())),
            folders: Arc::new(sqlite_folder_repo::SqliteFolderRepository::new(pool.clone())),
            files: Arc::new(sqlite_file_repo::SqliteFileRepository::new(pool.clone())),
            projects: Arc::new(project_repo),
            notes: Arc::new(sqlite_note_repo::SqliteNoteRepository::new(pool.clone())),
            tickets: Arc::new(sqlite_ticket_repo::SqliteTicketRepository::new(pool)),
            engine_name: "sqlite",
        })
    } else {
        Err(DomainError::Validation(format!(
            "Schéma DATABASE_URL non supporté (attendu sqlite: ou postgres://) : {database_url}"
        )))
    }
}

pub async fn connect_project_repository(database_url: &str) -> DomainResult<Arc<dyn ProjectRepository>> {
    Ok(connect_repositories(database_url).await?.projects)
}
