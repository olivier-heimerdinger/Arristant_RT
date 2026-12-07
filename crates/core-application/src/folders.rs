use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::Utc;
use core_domain::entities::folder::Folder;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::FolderRepository;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFolderInput {
    pub parent_folder_id: Option<Uuid>,
    pub name: String,
    pub color: Option<String>,
}

pub fn deserialize_double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Deserialize::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFolderInput {
    pub name: Option<String>,
    pub color: Option<String>,
    /// `Some(Some(parent))` = déplacer sous `parent`, `Some(None)` = déplacer à la racine, `None` = inchangé.
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub parent_folder_id: Option<Option<Uuid>>,
}

/// Vérifie si déplacer `folder_id` sous `new_parent_id` créerait un cycle dans l'arborescence.
pub fn would_create_folder_cycle(
    folders: &[Folder],
    folder_id: Uuid,
    new_parent_id: Option<Uuid>,
) -> bool {
    let Some(mut cursor) = new_parent_id else {
        return false;
    };
    if cursor == folder_id {
        return true;
    }
    let parent_of: HashMap<Uuid, Option<Uuid>> = folders
        .iter()
        .map(|f| (f.id, f.parent_folder_id))
        .collect();

    let mut visited = HashSet::new();
    while visited.insert(cursor) {
        match parent_of.get(&cursor).copied().flatten() {
            Some(p) if p == folder_id => return true,
            Some(p) => cursor = p,
            None => return false,
        }
    }
    false
}

/// Service applicatif de gestion hiérarchique des dossiers.
pub struct FolderService {
    repo: Arc<dyn FolderRepository>,
}

impl FolderService {
    pub fn new(repo: Arc<dyn FolderRepository>) -> Self {
        Self { repo }
    }

    pub async fn list_folders(&self, workspace_id: Uuid) -> DomainResult<Vec<Folder>> {
        self.repo.list_by_workspace(workspace_id).await
    }

    pub async fn create_folder(
        &self,
        workspace_id: Uuid,
        input: CreateFolderInput,
    ) -> DomainResult<Folder> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(DomainError::Validation("Le nom du dossier ne peut pas être vide.".into()));
        }
        let now = Utc::now();
        let folder = Folder {
            id: Uuid::now_v7(),
            workspace_id,
            parent_folder_id: input.parent_folder_id,
            name,
            color: input.color.unwrap_or_else(|| "#805ad5".into()),
            position: 0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.repo.create(&folder).await
    }

    pub async fn update_folder(&self, id: Uuid, input: UpdateFolderInput) -> DomainResult<Folder> {
        let mut folder = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Dossier {id} introuvable.")))?;

        if let Some(name) = input.name {
            let trimmed = name.trim().to_string();
            if trimmed.is_empty() {
                return Err(DomainError::Validation("Le nom du dossier ne peut pas être vide.".into()));
            }
            folder.name = trimmed;
        }
        if let Some(color) = input.color {
            folder.color = color;
        }
        if let Some(next_parent) = input.parent_folder_id {
            let all = self.repo.list_by_workspace(folder.workspace_id).await?;
            if would_create_folder_cycle(&all, folder.id, next_parent) {
                return Err(DomainError::Validation(
                    "Impossible de déplacer un dossier dans lui-même ou l'un de ses sous-dossiers.".into(),
                ));
            }
            folder.parent_folder_id = next_parent;
        }
        folder.updated_at = Utc::now();
        self.repo.update(&folder).await
    }

    pub async fn delete_folder(&self, id: Uuid) -> DomainResult<()> {
        self.repo.soft_delete(id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_folder(id: Uuid, parent: Option<Uuid>) -> Folder {
        let now = Utc::now();
        Folder {
            id,
            workspace_id: Uuid::now_v7(),
            parent_folder_id: parent,
            name: "F".into(),
            color: "#805ad5".into(),
            position: 0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }
    }

    #[test]
    fn detects_direct_and_nested_folder_cycles() {
        let a = Uuid::now_v7();
        let b = Uuid::now_v7();
        let c = Uuid::now_v7();
        let folders = vec![mk_folder(a, None), mk_folder(b, Some(a)), mk_folder(c, Some(b))];

        assert!(would_create_folder_cycle(&folders, a, Some(a)));
        assert!(would_create_folder_cycle(&folders, a, Some(c)));
        assert!(!would_create_folder_cycle(&folders, c, None));
        assert!(!would_create_folder_cycle(&folders, c, Some(a)));
    }
}
