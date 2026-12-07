use async_trait::async_trait;
use chrono::Utc;
use core_domain::entities::project::Project;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::ProjectRepository;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct PostgresProjectRepository {
    pool: PgPool,
}

impl PostgresProjectRepository {
    pub async fn connect(database_url: &str) -> DomainResult<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "postgres".into(),
                message: e.to_string(),
            })?;

        sqlx::migrate!("./migrations/postgres")
            .run(&pool)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "postgres-migrate".into(),
                message: e.to_string(),
            })?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    fn map_row(row: &sqlx::postgres::PgRow) -> Project {
        Project {
            id: row.get("id"),
            workspace_id: row.get("workspace_id"),
            folder_id: row.try_get("folder_id").ok().flatten(),
            key: row.get("key"),
            name: row.get("name"),
            description: row.get("description"),
            color: row.get("color"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            deleted_at: row.get("deleted_at"),
        }
    }
}

#[async_trait]
impl ProjectRepository for PostgresProjectRepository {
    async fn create(&self, project: &Project) -> DomainResult<Project> {
        sqlx::query(
            "INSERT INTO projects (id, workspace_id, folder_id, key, name, description, color, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(project.id)
        .bind(project.workspace_id)
        .bind(project.folder_id)
        .bind(&project.key)
        .bind(&project.name)
        .bind(&project.description)
        .bind(&project.color)
        .bind(project.created_at)
        .bind(project.updated_at)
        .bind(project.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "postgres".into(),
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
            provider: "postgres".into(),
            message: e.to_string(),
        })?;

        Ok(rows.iter().map(Self::map_row).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>> {
        let row = sqlx::query(
            "SELECT id, workspace_id, folder_id, key, name, description, color, created_at, updated_at, deleted_at
             FROM projects WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        })?;

        Ok(row.as_ref().map(Self::map_row))
    }

    async fn find_by_key(&self, key: &str) -> DomainResult<Option<Project>> {
        let row = sqlx::query(
            "SELECT id, workspace_id, folder_id, key, name, description, color, created_at, updated_at, deleted_at
             FROM projects WHERE key = $1 AND deleted_at IS NULL",
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        })?;

        Ok(row.as_ref().map(Self::map_row))
    }

    async fn update(&self, project: &Project) -> DomainResult<Project> {
        sqlx::query(
            "UPDATE projects SET name = $1, description = $2, color = $3, folder_id = $4, updated_at = $5 WHERE id = $6",
        )
        .bind(&project.name)
        .bind(&project.description)
        .bind(&project.color)
        .bind(project.folder_id)
        .bind(project.updated_at)
        .bind(project.id)
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        })?;
        Ok(project.clone())
    }

    async fn soft_delete(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now();
        sqlx::query("UPDATE projects SET deleted_at = $1, updated_at = $1 WHERE id = $2")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "postgres".into(),
                message: e.to_string(),
            })?;
        Ok(())
    }

    fn engine_name(&self) -> &'static str {
        "postgres"
    }
}
