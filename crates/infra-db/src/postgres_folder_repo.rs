use async_trait::async_trait;
use chrono::Utc;
use core_domain::entities::folder::Folder;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::FolderRepository;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct PostgresFolderRepository {
    pool: PgPool,
}

impl PostgresFolderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        }
    }

    fn map_row(row: &sqlx::postgres::PgRow) -> Folder {
        Folder {
            id: row.get("id"),
            workspace_id: row.get("workspace_id"),
            parent_folder_id: row.get("parent_folder_id"),
            name: row.get("name"),
            color: row.get("color"),
            position: row.get("position"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            deleted_at: row.get("deleted_at"),
        }
    }
}

#[async_trait]
impl FolderRepository for PostgresFolderRepository {
    async fn list_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<Folder>> {
        let rows = sqlx::query(
            "SELECT * FROM folders WHERE workspace_id = $1 AND deleted_at IS NULL ORDER BY position ASC, name ASC",
        )
        .bind(workspace_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_row).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Folder>> {
        let row = sqlx::query("SELECT * FROM folders WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(row.as_ref().map(Self::map_row))
    }

    async fn create(&self, f: &Folder) -> DomainResult<Folder> {
        sqlx::query(
            "INSERT INTO folders (id, workspace_id, parent_folder_id, name, color, position, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(f.id)
        .bind(f.workspace_id)
        .bind(f.parent_folder_id)
        .bind(&f.name)
        .bind(&f.color)
        .bind(f.position)
        .bind(f.created_at)
        .bind(f.updated_at)
        .bind(f.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn update(&self, f: &Folder) -> DomainResult<Folder> {
        sqlx::query(
            "UPDATE folders SET name = $1, color = $2, parent_folder_id = $3, position = $4, updated_at = $5 WHERE id = $6",
        )
        .bind(&f.name)
        .bind(&f.color)
        .bind(f.parent_folder_id)
        .bind(f.position)
        .bind(f.updated_at)
        .bind(f.id)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn soft_delete(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now();
        let _ = sqlx::query("UPDATE folders SET parent_folder_id = NULL WHERE parent_folder_id = $1")
            .bind(id)
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE pages SET folder_id = NULL WHERE folder_id = $1")
            .bind(id)
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE projects SET folder_id = NULL WHERE folder_id = $1")
            .bind(id)
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE tickets SET folder_id = NULL WHERE folder_id = $1")
            .bind(id)
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE attachments SET folder_id = NULL WHERE folder_id = $1")
            .bind(id)
            .execute(&self.pool)
            .await;
        sqlx::query("UPDATE folders SET deleted_at = $1, updated_at = $1 WHERE id = $2")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }
}
