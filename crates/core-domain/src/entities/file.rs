use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::workspace::DEFAULT_WORKSPACE_ID;

fn default_workspace_id() -> Uuid {
    DEFAULT_WORKSPACE_ID
}

/// Fichier téléversé dans un espace (et optionnellement rangé dans un dossier)
/// afin d'être listé, téléchargé et pointé depuis des docs, tickets ou projets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoredFile {
    pub id: Uuid,
    #[serde(default = "default_workspace_id")]
    pub workspace_id: Uuid,
    pub folder_id: Option<Uuid>,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub storage_key: String,
    pub created_at: DateTime<Utc>,
}
