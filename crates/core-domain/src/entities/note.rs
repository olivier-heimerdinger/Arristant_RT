use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::workspace::DEFAULT_WORKSPACE_ID;

fn default_workspace_id() -> Uuid {
    DEFAULT_WORKSPACE_ID
}

/// Carnet de notes ou espace documentaire (niveau 1, type OneNote).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notebook {
    pub id: Uuid,
    #[serde(default = "default_workspace_id")]
    pub workspace_id: Uuid,
    pub project_id: Option<Uuid>,
    pub title: String,
    pub icon: Option<String>,
    pub color: String,
    pub position: i32,
    pub is_documentation: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Section thématique au sein d'un carnet (niveau 2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub id: Uuid,
    pub notebook_id: Uuid,
    pub title: String,
    pub color: String,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Distingue une note rapide d'une page de documentation structurée.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PageKind {
    Note,
    Doc,
}

/// Page (ou sous-page) au format Markdown canonique, éditable en WYSIWYG ou Markdown.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: Uuid,
    pub section_id: Uuid,
    pub parent_page_id: Option<Uuid>,
    #[serde(default)]
    pub folder_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub content_md: String,
    pub kind: PageKind,
    pub position: i32,
    pub is_pinned: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Révision historique d'une page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageRevision {
    pub id: Uuid,
    pub page_id: Uuid,
    pub content_md: String,
    pub summary: Option<String>,
    pub created_at: DateTime<Utc>,
}
