use async_trait::async_trait;
use chrono::Utc;
use core_domain::entities::note::{Notebook, Page, PageKind, PageRevision, Section};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::NoteRepository;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct PostgresNoteRepository {
    pool: PgPool,
}

impl PostgresNoteRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        }
    }

    fn map_notebook(row: &sqlx::postgres::PgRow) -> Notebook {
        Notebook {
            id: row.get("id"),
            workspace_id: row.get("workspace_id"),
            project_id: row.get("project_id"),
            title: row.get("title"),
            icon: row.get("icon"),
            color: row.get("color"),
            position: row.get("position"),
            is_documentation: row.get("is_documentation"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            deleted_at: row.get("deleted_at"),
        }
    }

    fn map_section(row: &sqlx::postgres::PgRow) -> Section {
        Section {
            id: row.get("id"),
            notebook_id: row.get("notebook_id"),
            title: row.get("title"),
            color: row.get("color"),
            position: row.get("position"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            deleted_at: row.get("deleted_at"),
        }
    }

    fn map_page(row: &sqlx::postgres::PgRow) -> Page {
        let kind_str: String = row.get("kind");
        Page {
            id: row.get("id"),
            section_id: row.get("section_id"),
            parent_page_id: row.get("parent_page_id"),
            folder_id: row.get("folder_id"),
            title: row.get("title"),
            slug: row.get("slug"),
            content_md: row.get("content_md"),
            kind: if kind_str == "doc" { PageKind::Doc } else { PageKind::Note },
            position: row.get("position"),
            is_pinned: row.get("is_pinned"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            deleted_at: row.get("deleted_at"),
        }
    }
}

#[async_trait]
impl NoteRepository for PostgresNoteRepository {
    async fn create_notebook(&self, nb: &Notebook) -> DomainResult<Notebook> {
        sqlx::query(
            "INSERT INTO notebooks (id, workspace_id, project_id, title, icon, color, position, is_documentation, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(nb.id)
        .bind(nb.workspace_id)
        .bind(nb.project_id)
        .bind(&nb.title)
        .bind(&nb.icon)
        .bind(&nb.color)
        .bind(nb.position)
        .bind(nb.is_documentation)
        .bind(nb.created_at)
        .bind(nb.updated_at)
        .bind(nb.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(nb.clone())
    }

    async fn list_notebooks(&self) -> DomainResult<Vec<Notebook>> {
        let rows = sqlx::query(
            "SELECT * FROM notebooks WHERE deleted_at IS NULL ORDER BY position ASC, created_at ASC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_notebook).collect())
    }

    async fn soft_delete_notebook(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now();
        sqlx::query("UPDATE notebooks SET deleted_at = $1, updated_at = $1 WHERE id = $2")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_section(&self, sec: &Section) -> DomainResult<Section> {
        sqlx::query(
            "INSERT INTO sections (id, notebook_id, title, color, position, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(sec.id)
        .bind(sec.notebook_id)
        .bind(&sec.title)
        .bind(&sec.color)
        .bind(sec.position)
        .bind(sec.created_at)
        .bind(sec.updated_at)
        .bind(sec.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(sec.clone())
    }

    async fn list_sections(&self, notebook_id: Uuid) -> DomainResult<Vec<Section>> {
        let rows = sqlx::query(
            "SELECT * FROM sections WHERE notebook_id = $1 AND deleted_at IS NULL ORDER BY position ASC, created_at ASC",
        )
        .bind(notebook_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_section).collect())
    }

    async fn soft_delete_section(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now();
        sqlx::query("UPDATE sections SET deleted_at = $1, updated_at = $1 WHERE id = $2")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_page(&self, page: &Page) -> DomainResult<Page> {
        sqlx::query(
            "INSERT INTO pages (id, section_id, parent_page_id, folder_id, title, slug, content_md, kind, position, is_pinned, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(page.id)
        .bind(page.section_id)
        .bind(page.parent_page_id)
        .bind(page.folder_id)
        .bind(&page.title)
        .bind(&page.slug)
        .bind(&page.content_md)
        .bind(if page.kind == PageKind::Doc { "doc" } else { "note" })
        .bind(page.position)
        .bind(page.is_pinned)
        .bind(page.created_at)
        .bind(page.updated_at)
        .bind(page.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(page.clone())
    }

    async fn list_pages(&self, section_id: Uuid) -> DomainResult<Vec<Page>> {
        let rows = sqlx::query(
            "SELECT * FROM pages WHERE section_id = $1 AND deleted_at IS NULL ORDER BY is_pinned DESC, position ASC, updated_at DESC",
        )
        .bind(section_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_page).collect())
    }

    async fn find_page(&self, id: Uuid) -> DomainResult<Option<Page>> {
        let row = sqlx::query("SELECT * FROM pages WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(row.as_ref().map(Self::map_page))
    }

    async fn update_page(&self, page: &Page) -> DomainResult<Page> {
        sqlx::query(
            "UPDATE pages SET title = $1, slug = $2, content_md = $3, section_id = $4, folder_id = $5, is_pinned = $6, updated_at = $7 WHERE id = $8",
        )
        .bind(&page.title)
        .bind(&page.slug)
        .bind(&page.content_md)
        .bind(page.section_id)
        .bind(page.folder_id)
        .bind(page.is_pinned)
        .bind(page.updated_at)
        .bind(page.id)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(page.clone())
    }

    async fn soft_delete_page(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now();
        sqlx::query("UPDATE pages SET deleted_at = $1, updated_at = $1 WHERE id = $2")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_revision(&self, rev: &PageRevision) -> DomainResult<PageRevision> {
        sqlx::query(
            "INSERT INTO page_revisions (id, page_id, content_md, summary, created_at) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(rev.id)
        .bind(rev.page_id)
        .bind(&rev.content_md)
        .bind(&rev.summary)
        .bind(rev.created_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rev.clone())
    }

    async fn list_revisions(&self, page_id: Uuid) -> DomainResult<Vec<PageRevision>> {
        let rows = sqlx::query(
            "SELECT * FROM page_revisions WHERE page_id = $1 ORDER BY created_at DESC LIMIT 30",
        )
        .bind(page_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;

        Ok(rows
            .iter()
            .map(|row| PageRevision {
                id: row.get("id"),
                page_id: row.get("page_id"),
                content_md: row.get("content_md"),
                summary: row.get("summary"),
                created_at: row.get("created_at"),
            })
            .collect())
    }
}
