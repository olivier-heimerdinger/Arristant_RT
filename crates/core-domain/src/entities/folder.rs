use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::workspace::DEFAULT_WORKSPACE_ID;

fn default_workspace_id() -> Uuid {
    DEFAULT_WORKSPACE_ID
}

/// Dossier hiérarchique pouvant contenir sous-dossiers, documents, fichiers, tickets et projets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Folder {
    pub id: Uuid,
    #[serde(default = "default_workspace_id")]
    pub workspace_id: Uuid,
    pub parent_folder_id: Option<Uuid>,
    pub name: String,
    pub color: String,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}
