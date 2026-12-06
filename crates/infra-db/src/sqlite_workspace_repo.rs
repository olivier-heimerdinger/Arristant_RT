use async_trait::async_trait;
use chrono::{DateTime, Utc};
use core_domain::entities::workspace::Workspace;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::WorkspaceRepository;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

pub struct SqliteWorkspaceRepository {
    pool: SqlitePool,
}

impl SqliteWorkspaceRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        }
    }

    fn map_row(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Workspace> {
        let id_str: String = row.get("id");
        let created_str: String = row.get("created_at");
        let updated_str: String = row.get("updated_at");
        Ok(Workspace {
            id: Uuid::parse_str(&id_str).map_err(Self::err)?,
            slug: row.get("slug"),
            name: row.get("name"),
            owner_username: row.get("owner_username"),
            is_guest: row.get::<i64, _>("is_guest") != 0,
            created_at: DateTime::parse_from_rfc3339(&created_str)
                .map(|dt| dt.with_timezone(&Utc))
                .map_err(Self::err)?,
            updated_at: DateTime::parse_from_rfc3339(&updated_str)
                .map(|dt| dt.with_timezone(&Utc))
                .map_err(Self::err)?,
        })
    }
}

#[async_trait]
impl WorkspaceRepository for SqliteWorkspaceRepository {
    async fn list_for_owner(&self, owner_username: &str, include_all: bool) -> DomainResult<Vec<Workspace>> {
        let rows = if include_all {
            sqlx::query("SELECT * FROM workspaces ORDER BY is_guest ASC, created_at ASC")
                .fetch_all(&self.pool)
                .await
                .map_err(Self::err)?
        } else {
            sqlx::query("SELECT * FROM workspaces WHERE owner_username = ? ORDER BY created_at ASC")
                .bind(owner_username)
                .fetch_all(&self.pool)
                .await
                .map_err(Self::err)?
        };
        rows.iter().map(Self::map_row).collect()
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Workspace>> {
        let row = sqlx::query("SELECT * FROM workspaces WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        row.as_ref().map(Self::map_row).transpose()
    }

    async fn find_by_slug(&self, slug: &str) -> DomainResult<Option<Workspace>> {
        let row = sqlx::query("SELECT * FROM workspaces WHERE slug = ?")
            .bind(slug)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        row.as_ref().map(Self::map_row).transpose()
    }

    async fn create(&self, ws: &Workspace) -> DomainResult<Workspace> {
        sqlx::query(
            "INSERT INTO workspaces (id, slug, name, owner_username, is_guest, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(ws.id.to_string())
        .bind(&ws.slug)
        .bind(&ws.name)
        .bind(&ws.owner_username)
        .bind(if ws.is_guest { 1 } else { 0 })
        .bind(ws.created_at.to_rfc3339())
        .bind(ws.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(ws.clone())
    }
}
