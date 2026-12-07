use async_trait::async_trait;
use chrono::{DateTime, Utc};
use core_domain::entities::project::Project;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::ProjectRepository;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::str::FromStr;
use uuid::Uuid;

pub struct SqliteProjectRepository {
    pool: SqlitePool,
}

impl SqliteProjectRepository {
    pub async fn connect(database_url: &str) -> DomainResult<Self> {
        let options = SqliteConnectOptions::from_str(database_url)
            .map_err(|e| DomainError::Infrastructure {
                provider: "sqlite".into(),
                message: e.to_string(),
            })?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "sqlite".into(),
                message: e.to_string(),
            })?;

        sqlx::migrate!("./migrations/sqlite")
            .run(&pool)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "sqlite-migrate".into(),
                message: e.to_string(),
            })?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    fn map_row(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Project> {
        let id_str: String = row.get("id");
        let ws_str: String = row.get("workspace_id");
        let folder_str: Option<String> = row.try_get("folder_id").ok().flatten();
        let created_str: String = row.get("created_at");
        let updated_str: String = row.get("updated_at");
        let deleted_str: Option<String> = row.get("deleted_at");

        Ok(Project {
            id: Uuid::parse_str(&id_str).map_err(|e| DomainError::Infrastructure {
                provider: "sqlite".into(),
                message: e.to_string(),
            })?,
            workspace_id: Uuid::parse_str(&ws_str).map_err(|e| DomainError::Infrastructure {
                provider: "sqlite".into(),
                message: e.to_string(),
            })?,
            folder_id: folder_str
                .as_deref()
                .map(|s| {
                    Uuid::parse_str(s).map_err(|e| DomainError::Infrastructure {
                        provider: "sqlite".into(),
                        message: e.to_string(),
                    })
                })
                .transpose()?,
            key: row.get("key"),
            name: row.get("name"),
            description: row.get("description"),
            color: row.get("color"),
            created_at: DateTime::parse_from_rfc3339(&created_str)
                .map(|dt| dt.with_timezone(&Utc))
                .map_err(|e| DomainError::Infrastructure {
                    provider: "sqlite".into(),
                    message: e.to_string(),
                })?,
            updated_at: DateTime::parse_from_rfc3339(&updated_str)
                .map(|dt| dt.with_timezone(&Utc))
                .map_err(|e| DomainError::Infrastructure {
                    provider: "sqlite".into(),
                    message: e.to_string(),
                })?,
            deleted_at: deleted_str
                .map(|s| DateTime::parse_from_rfc3339(&s).map(|dt| dt.with_timezone(&Utc)))
                .transpose()
                .map_err(|e| DomainError::Infrastructure {
                    provider: "sqlite".into(),
                    message: e.to_string(),
                })?,
        })
    }
}

#[async_trait]
impl ProjectRepository for SqliteProjectRepository {
    async fn create(&self, project: &Project) -> DomainResult<Project> {
        sqlx::query(
            "INSERT INTO projects (id, workspace_id, folder_id, key, name, description, color, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(project.id.to_string())
        .bind(project.workspace_id.to_string())
        .bind(project.folder_id.map(|u| u.to_string()))
        .bind(&project.key)
        .bind(&project.name)
        .bind(&project.description)
        .bind(&project.color)
        .bind(project.created_at.to_rfc3339())
        .bind(project.updated_at.to_rfc3339())
        .bind(project.deleted_at.map(|d| d.to_rfc3339()))
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        })?;

        Ok(project.clone())
    }

    async fn list(&self) -> DomainResult<Vec<Project>> {
        let rows = sqlx::query(
            "SELECT id, workspace_id, folder_id, key, name, description, color, created_at, updated_at, deleted_at
             FROM projects WHERE deleted_at IS NULL ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        })?;

        rows.iter().map(Self::map_row).collect()
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>> {
        let row = sqlx::query(
            "SELECT id, workspace_id, folder_id, key, name, description, color, created_at, updated_at, deleted_at
             FROM projects WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        })?;

        row.as_ref().map(Self::map_row).transpose()
    }

    async fn find_by_key(&self, key: &str) -> DomainResult<Option<Project>> {
        let row = sqlx::query(
            "SELECT id, workspace_id, folder_id, key, name, description, color, created_at, updated_at, deleted_at
             FROM projects WHERE key = ? AND deleted_at IS NULL",
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        })?;

        row.as_ref().map(Self::map_row).transpose()
    }

    async fn update(&self, project: &Project) -> DomainResult<Project> {
        sqlx::query(
            "UPDATE projects SET name = ?, description = ?, color = ?, folder_id = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&project.name)
        .bind(&project.description)
        .bind(&project.color)
        .bind(project.folder_id.map(|u| u.to_string()))
        .bind(project.updated_at.to_rfc3339())
        .bind(project.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        })?;
        Ok(project.clone())
    }

    async fn soft_delete(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE projects SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "sqlite".into(),
                message: e.to_string(),
            })?;
        Ok(())
    }

    fn engine_name(&self) -> &'static str {
        "sqlite"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sqlite_in_memory_project_crud() {
        let repo = SqliteProjectRepository::connect("sqlite::memory:").await.unwrap();
        let project = Project::new("RT".into(), "Assistant R.T.".into(), Some("Core".into()), None).unwrap();

        repo.create(&project).await.unwrap();

        let listed = repo.list().await.unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].key, "RT");

        repo.soft_delete(project.id).await.unwrap();
        assert!(repo.list().await.unwrap().is_empty());
    }
}
