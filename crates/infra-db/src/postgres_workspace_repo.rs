use async_trait::async_trait;
use core_domain::entities::workspace::Workspace;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::WorkspaceRepository;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct PostgresWorkspaceRepository {
    pool: PgPool,
}

impl PostgresWorkspaceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        }
    }

    fn map_row(row: &sqlx::postgres::PgRow) -> Workspace {
        Workspace {
            id: row.get("id"),
            slug: row.get("slug"),
            name: row.get("name"),
            owner_username: row.get("owner_username"),
            is_guest: row.get("is_guest"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
}

#[async_trait]
impl WorkspaceRepository for PostgresWorkspaceRepository {
    async fn list_for_owner(&self, owner_username: &str, include_all: bool) -> DomainResult<Vec<Workspace>> {
        let rows = if include_all {
            sqlx::query("SELECT * FROM workspaces ORDER BY is_guest ASC, created_at ASC")
                .fetch_all(&self.pool)
                .await
                .map_err(Self::err)?
        } else {
            sqlx::query("SELECT * FROM workspaces WHERE owner_username = $1 ORDER BY created_at ASC")
                .bind(owner_username)
                .fetch_all(&self.pool)
                .await
                .map_err(Self::err)?
        };
        Ok(rows.iter().map(Self::map_row).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Workspace>> {
        let row = sqlx::query("SELECT * FROM workspaces WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(row.as_ref().map(Self::map_row))
    }

    async fn find_by_slug(&self, slug: &str) -> DomainResult<Option<Workspace>> {
        let row = sqlx::query("SELECT * FROM workspaces WHERE slug = $1")
            .bind(slug)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(row.as_ref().map(Self::map_row))
    }

    async fn create(&self, ws: &Workspace) -> DomainResult<Workspace> {
        sqlx::query(
            "INSERT INTO workspaces (id, slug, name, owner_username, is_guest, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(ws.id)
        .bind(&ws.slug)
        .bind(&ws.name)
        .bind(&ws.owner_username)
        .bind(ws.is_guest)
        .bind(ws.created_at)
        .bind(ws.updated_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(ws.clone())
    }
}
