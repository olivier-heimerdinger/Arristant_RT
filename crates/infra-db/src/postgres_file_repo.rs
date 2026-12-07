use async_trait::async_trait;
use core_domain::entities::file::StoredFile;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::FileRepository;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct PostgresFileRepository {
    pool: PgPool,
}

impl PostgresFileRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        }
    }

    fn map_row(row: &sqlx::postgres::PgRow) -> StoredFile {
        StoredFile {
            id: row.get("id"),
            workspace_id: row.get("entity_id"),
            folder_id: row.try_get("folder_id").ok().flatten(),
            filename: row.get("filename"),
            mime_type: row.get("mime_type"),
            size_bytes: row.get("size_bytes"),
            storage_key: row.get("storage_key"),
            created_at: row.get("created_at"),
        }
    }
}

#[async_trait]
impl FileRepository for PostgresFileRepository {
    async fn list_by_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<StoredFile>> {
        let rows = sqlx::query(
            "SELECT id, entity_id, folder_id, filename, mime_type, size_bytes, storage_key, created_at
             FROM attachments
             WHERE entity_type = 'workspace' AND entity_id = $1
             ORDER BY created_at DESC",
        )
        .bind(workspace_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_row).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<StoredFile>> {
        let row = sqlx::query(
            "SELECT id, entity_id, folder_id, filename, mime_type, size_bytes, storage_key, created_at
             FROM attachments
             WHERE id = $1 AND entity_type = 'workspace'",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(row.as_ref().map(Self::map_row))
    }

    async fn create(&self, f: &StoredFile) -> DomainResult<StoredFile> {
        sqlx::query(
            "INSERT INTO attachments (id, entity_type, entity_id, folder_id, filename, mime_type, size_bytes, storage_key, created_at)
             VALUES ($1, 'workspace', $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(f.id)
        .bind(f.workspace_id)
        .bind(f.folder_id)
        .bind(&f.filename)
        .bind(&f.mime_type)
        .bind(f.size_bytes)
        .bind(&f.storage_key)
        .bind(f.created_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn update(&self, f: &StoredFile) -> DomainResult<StoredFile> {
        sqlx::query("UPDATE attachments SET filename = $1, folder_id = $2 WHERE id = $3")
            .bind(&f.filename)
            .bind(f.folder_id)
            .bind(f.id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(f.clone())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM attachments WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }
}
