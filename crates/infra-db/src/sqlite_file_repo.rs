use async_trait::async_trait;
use chrono::{DateTime, Utc};
use core_domain::entities::file::StoredFile;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::FileRepository;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

pub struct SqliteFileRepository {
    pool: SqlitePool,
}

impl SqliteFileRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "sqlite".into(),
            message: e.to_string(),
        }
    }

    fn map_row(row: &sqlx::sqlite::SqliteRow) -> DomainResult<StoredFile> {
        let id_str: String = row.get("id");
        let ws_str: String = row.get("entity_id");
        let folder_str: Option<String> = row.try_get("folder_id").ok().flatten();
        let created_str: String = row.get("created_at");

        Ok(StoredFile {
            id: Uuid::parse_str(&id_str).map_err(Self::err)?,
            workspace_id: Uuid::parse_str(&ws_str).map_err(Self::err)?,
            folder_id: folder_str
                .as_deref()
                .map(|s| Uuid::parse_str(s).map_err(Self::err))
                .transpose()?,
            filename: row.get("filename"),
            mime_type: row.get("mime_type"),
            size_bytes: row.get("size_bytes"),
            storage_key: row.get("storage_key"),
            created_at: DateTime::parse_from_rfc3339(&created_str)
                .map(|dt| dt.with_timezone(&Utc))
                .map_err(Self::err)?,
        })
    }
}

#[async_trait]
impl FileRepository for SqliteFileRepository {
    async fn list_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<StoredFile>> {
        let rows = sqlx::query(
            "SELECT id, entity_id, folder_id, filename, mime_type, size_bytes, storage_key, created_at
             FROM attachments
             WHERE entity_type = 'workspace' AND entity_id = ?
             ORDER BY created_at DESC",
        )
        .bind(workspace_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        rows.iter().map(Self::map_row).collect()
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<StoredFile>> {
        let row = sqlx::query(
            "SELECT id, entity_id, folder_id, filename, mime_type, size_bytes, storage_key, created_at
             FROM attachments
             WHERE id = ? AND entity_type = 'workspace'",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::err)?;
        row.as_ref().map(Self::map_row).transpose()
    }

    async fn create(&self, f: &StoredFile) -> DomainResult<StoredFile> {
        sqlx::query(
            "INSERT INTO attachments (id, entity_type, entity_id, folder_id, filename, mime_type, size_bytes, storage_key, created_at)
             VALUES (?, 'workspace', ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(f.id.to_string())
        .bind(f.workspace_id.to_string())
        .bind(f.folder_id.map(|u| u.to_string()))
        .bind(&f.filename)
        .bind(&f.mime_type)
        .bind(f.size_bytes)
        .bind(&f.storage_key)
        .bind(f.created_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn update(&self, f: &StoredFile) -> DomainResult<StoredFile> {
        sqlx::query("UPDATE attachments SET filename = ?, folder_id = ? WHERE id = ?")
            .bind(&f.filename)
            .bind(f.folder_id.map(|u| u.to_string()))
            .bind(f.id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM attachments WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }
}
