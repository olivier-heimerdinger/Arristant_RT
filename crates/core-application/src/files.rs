use std::sync::Arc;

use chrono::Utc;
use core_domain::entities::file::StoredFile;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::FileRepository;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFileInput {
    pub filename: Option<String>,
    /// `Some(Some(folder_id))` = ranger dans ce dossier, `Some(None)` = racine, `None` = inchangé.
    #[serde(default, deserialize_with = "crate::folders::deserialize_double_option")]
    pub folder_id: Option<Option<Uuid>>,
}

/// Service applicatif de gestion des métadonnées de fichiers rangés dans les dossiers.
pub struct FileService {
    repo: Arc<dyn FileRepository>,
}

impl FileService {
    pub fn new(repo: Arc<dyn FileRepository>) -> Self {
        Self { repo }
    }

    pub async fn list_files(&self, workspace_id: Uuid) -> DomainResult<Vec<StoredFile>> {
        self.repo.list_by_workspace(workspace_id).await
    }

    pub async fn find_file(&self, id: Uuid) -> DomainResult<Option<StoredFile>> {
        self.repo.find_by_id(id).await
    }

    pub async fn register_file(
        &self,
        workspace_id: Uuid,
        folder_id: Option<Uuid>,
        filename: String,
        mime_type: String,
        size_bytes: i64,
        storage_key: String,
    ) -> DomainResult<StoredFile> {
        let trimmed = filename.trim().to_string();
        if trimmed.is_empty() {
            return Err(DomainError::Validation("Le nom du fichier ne peut pas être vide.".into()));
        }
        let file = StoredFile {
            id: Uuid::now_v7(),
            workspace_id,
            folder_id,
            filename: trimmed,
            mime_type,
            size_bytes,
            storage_key,
            created_at: Utc::now(),
        };
        self.repo.create(&file).await
    }

    pub async fn update_file(&self, id: Uuid, input: UpdateFileInput) -> DomainResult<StoredFile> {
        let mut file = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Fichier {id} introuvable.")))?;

        if let Some(name) = input.filename {
            let trimmed = name.trim().to_string();
            if trimmed.is_empty() {
                return Err(DomainError::Validation("Le nom du fichier ne peut pas être vide.".into()));
            }
            file.filename = trimmed;
        }
        if let Some(next_folder) = input.folder_id {
            file.folder_id = next_folder;
        }
        self.repo.update(&file).await
    }

    pub async fn delete_file(&self, id: Uuid) -> DomainResult<()> {
        self.repo.delete(id).await
    }
}
