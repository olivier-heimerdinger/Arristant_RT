use async_trait::async_trait;
use chrono::{DateTime, Utc};
use core_domain::entities::folder::Folder;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::FolderRepository;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

pub struct SqliteFolderRepository {
    pool: SqlitePool,
}

impl SqliteFolderRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        }
    }

    fn parse_uuid(s: &str) -> DomainResult<Uuid> {
        Uuid::parse_str(s).map_err(Self::err)
    }

    fn parse_dt(s: &str) -> DomainResult<DateTime<Utc>> {
        DateTime::parse_from_rfc3339(s)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(Self::err)
    }

    fn map_row(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Folder> {
        let parent_id: Option<String> = row.get("parent_folder_id");
        let deleted_at: Option<String> = row.get("deleted_at");
        Ok(Folder {
            id: Self::parse_uuid(&row.get::<String, _>("id"))?,
            workspace_id: Self::parse_uuid(&row.get::<String, _>("workspace_id"))?,
            parent_folder_id: parent_id.as_deref().map(Self::parse_uuid).transpose()?,
            name: row.get("name"),
            color: row.get("color"),
            position: row.get("position"),
            created_at: Self::parse_dt(&row.get::<String, _>("created_at"))?,
            updated_at: Self::parse_dt(&row.get::<String, _>("updated_at"))?,
            deleted_at: deleted_at.as_deref().map(Self::parse_dt).transpose()?,
        })
    }
}

#[async_trait]
impl FolderRepository for SqliteFolderRepository {
    async fn list_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<Folder>> {
        let rows = sqlx::query(
            "SELECT * FROM folders WHERE workspace_id = ? AND deleted_at IS NULL ORDER BY position ASC, name ASC",
        )
        .bind(workspace_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        rows.iter().map(Self::map_row).collect()
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Folder>> {
        let row = sqlx::query("SELECT * FROM folders WHERE id = ? AND deleted_at IS NULL")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        row.as_ref().map(Self::map_row).transpose()
    }

    async fn create(&self, f: &Folder) -> DomainResult<Folder> {
        sqlx::query(
            "INSERT INTO folders (id, workspace_id, parent_folder_id, name, color, position, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(f.id.to_string())
        .bind(f.workspace_id.to_string())
        .bind(f.parent_folder_id.map(|u| u.to_string()))
        .bind(&f.name)
        .bind(&f.color)
        .bind(f.position)
        .bind(f.created_at.to_rfc3339())
        .bind(f.updated_at.to_rfc3339())
        .bind(f.deleted_at.map(|d| d.to_rfc3339()))
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn update(&self, f: &Folder) -> DomainResult<Folder> {
        sqlx::query(
            "UPDATE folders SET name = ?, color = ?, parent_folder_id = ?, position = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&f.name)
        .bind(&f.color)
        .bind(f.parent_folder_id.map(|u| u.to_string()))
        .bind(f.position)
        .bind(f.updated_at.to_rfc3339())
        .bind(f.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn soft_delete(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now().to_rfc3339();
        // Détache proprement les sous-dossiers et pages avant soft-delete
        let _ = sqlx::query("UPDATE folders SET parent_folder_id = NULL WHERE parent_folder_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE pages SET folder_id = NULL WHERE folder_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE projects SET folder_id = NULL WHERE folder_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE tickets SET folder_id = NULL WHERE folder_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await;
        let _ = sqlx::query("UPDATE attachments SET folder_id = NULL WHERE folder_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await;
        sqlx::query("UPDATE folders SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }
}
