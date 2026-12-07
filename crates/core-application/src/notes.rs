use std::sync::Arc;

use chrono::Utc;
use core_domain::entities::note::{Notebook, Page, PageKind, PageRevision, Section};
use core_domain::entities::workspace::DEFAULT_WORKSPACE_ID;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::NoteRepository;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateNotebookInput {
    pub project_id: Option<Uuid>,
    pub title: String,
    pub color: Option<String>,
    pub is_documentation: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSectionInput {
    pub notebook_id: Uuid,
    pub title: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePageInput {
    pub section_id: Uuid,
    pub parent_page_id: Option<Uuid>,
    pub folder_id: Option<Uuid>,
    pub title: String,
    pub content_md: Option<String>,
    pub kind: Option<PageKind>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePageInput {
    pub title: Option<String>,
    pub content_md: Option<String>,
    pub section_id: Option<Uuid>,
    #[serde(default, deserialize_with = "crate::folders::deserialize_double_option")]
    pub folder_id: Option<Option<Uuid>>,
    pub is_pinned: Option<bool>,
    pub save_revision: Option<bool>,
    pub revision_summary: Option<String>,
}

pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in title.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    slug.trim_end_matches('-').to_string()
}

/// Service applicatif gérant la hiérarchie type OneNote (Carnets -> Sections -> Pages/Sous-pages).
pub struct NoteService {
    repo: Arc<dyn NoteRepository>,
}

impl NoteService {
    pub fn new(repo: Arc<dyn NoteRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_notebook(&self, input: CreateNotebookInput) -> DomainResult<Notebook> {
        self.create_notebook_in_workspace(DEFAULT_WORKSPACE_ID, input).await
    }

    pub async fn create_notebook_in_workspace(
        &self,
        workspace_id: Uuid,
        input: CreateNotebookInput,
    ) -> DomainResult<Notebook> {
        let title = input.title.trim().to_string();
        if title.is_empty() {
            return Err(DomainError::Validation("Le titre du carnet ne peut pas être vide.".into()));
        }
        let now = Utc::now();
        let notebook = Notebook {
            id: Uuid::now_v7(),
            workspace_id,
            project_id: input.project_id,
            title,
            icon: None,
            color: input.color.unwrap_or_else(|| "#1e87f0".into()),
            position: 0,
            is_documentation: input.is_documentation.unwrap_or(false),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.repo.create_notebook(&notebook).await
    }

    pub async fn list_notebooks(&self) -> DomainResult<Vec<Notebook>> {
        self.repo.list_notebooks().await
    }

    pub async fn list_notebooks_in_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<Notebook>> {
        self.repo.list_notebooks_by_workspace(workspace_id).await
    }

    pub async fn delete_notebook(&self, id: Uuid) -> DomainResult<()> {
        self.repo.soft_delete_notebook(id).await
    }

    pub async fn create_section(&self, input: CreateSectionInput) -> DomainResult<Section> {
        let title = input.title.trim().to_string();
        if title.is_empty() {
            return Err(DomainError::Validation("Le titre de la section ne peut pas être vide.".into()));
        }
        let now = Utc::now();
        let section = Section {
            id: Uuid::now_v7(),
            notebook_id: input.notebook_id,
            title,
            color: input.color.unwrap_or_else(|| "#32d296".into()),
            position: 0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.repo.create_section(&section).await
    }

    pub async fn list_sections(&self, notebook_id: Uuid) -> DomainResult<Vec<Section>> {
        self.repo.list_sections(notebook_id).await
    }

    pub async fn delete_section(&self, id: Uuid) -> DomainResult<()> {
        self.repo.soft_delete_section(id).await
    }

    pub async fn create_page(&self, input: CreatePageInput) -> DomainResult<Page> {
        let title = input.title.trim().to_string();
        if title.is_empty() {
            return Err(DomainError::Validation("Le titre de la page ne peut pas être vide.".into()));
        }
        let now = Utc::now();
        let slug = slugify(&title);
        let page = Page {
            id: Uuid::now_v7(),
            section_id: input.section_id,
            parent_page_id: input.parent_page_id,
            folder_id: input.folder_id,
            title,
            slug: if slug.is_empty() { "sans-titre".into() } else { slug },
            content_md: input.content_md.unwrap_or_default(),
            kind: input.kind.unwrap_or(PageKind::Note),
            position: 0,
            is_pinned: false,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.repo.create_page(&page).await
    }

    pub async fn list_pages(&self, section_id: Uuid) -> DomainResult<Vec<Page>> {
        self.repo.list_pages(section_id).await
    }

    pub async fn update_page(&self, id: Uuid, input: UpdatePageInput) -> DomainResult<Page> {
        let mut page = self
            .repo
            .find_page(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Page {id} introuvable.")))?;

        let previous_content = page.content_md.clone();

        if let Some(title) = input.title {
            let trimmed = title.trim().to_string();
            if trimmed.is_empty() {
                return Err(DomainError::Validation("Le titre de la page ne peut pas être vide.".into()));
            }
            page.slug = slugify(&trimmed);
            page.title = trimmed;
        }
        if let Some(content_md) = input.content_md {
            page.content_md = content_md;
        }
        if let Some(section_id) = input.section_id {
            page.section_id = section_id;
        }
        if let Some(folder_id) = input.folder_id {
            page.folder_id = folder_id;
        }
        if let Some(is_pinned) = input.is_pinned {
            page.is_pinned = is_pinned;
        }

        page.updated_at = Utc::now();

        if input.save_revision.unwrap_or(false) && previous_content != page.content_md {
            let revision = PageRevision {
                id: Uuid::now_v7(),
                page_id: page.id,
                content_md: previous_content,
                summary: input.revision_summary,
                created_at: Utc::now(),
            };
            self.repo.create_revision(&revision).await?;
        }

        self.repo.update_page(&page).await
    }

    pub async fn delete_page(&self, id: Uuid) -> DomainResult<()> {
        self.repo.soft_delete_page(id).await
    }

    pub async fn list_revisions(&self, page_id: Uuid) -> DomainResult<Vec<PageRevision>> {
        self.repo.list_revisions(page_id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_handles_spaces_and_symbols() {
        assert_eq!(slugify("Architecture Podman & Rust!"), "architecture-podman-rust");
        assert_eq!(slugify("   Sprint 2   "), "sprint-2");
    }
}
