//! Adaptateur de persistance duale : SQLite (Desktop) et PostgreSQL (Webservice).

pub mod postgres_repo;
pub mod sqlite_repo;

use std::sync::Arc;

use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::ProjectRepository;

/// Fabrique un `ProjectRepository` à partir de `DATABASE_URL` (`sqlite://...` ou `postgres://...`).
pub async fn connect_project_repository(database_url: &str) -> DomainResult<Arc<dyn ProjectRepository>> {
    if database_url.starts_with("postgres://") || database_url.starts_with("postgresql://") {
        let repo = postgres_repo::PostgresProjectRepository::connect(database_url).await?;
        Ok(Arc::new(repo))
    } else if database_url.starts_with("sqlite:") {
        let repo = sqlite_repo::SqliteProjectRepository::connect(database_url).await?;
        Ok(Arc::new(repo))
    } else {
        Err(DomainError::Validation(format!(
            "Schéma DATABASE_URL non supporté (attendu sqlite: ou postgres://) : {database_url}"
        )))
    }
}
