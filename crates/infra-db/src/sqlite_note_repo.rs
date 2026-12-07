use async_trait::async_trait;
use chrono::{DateTime, Utc};
use core_domain::entities::note::{Notebook, Page, PageKind, PageRevision, Section};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::NoteRepository;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

pub struct SqliteNoteRepository {
    pool: SqlitePool,
}

impl SqliteNoteRepository {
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

    fn map_notebook(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Notebook> {
        let project_id: Option<String> = row.get("project_id");
        let deleted_at: Option<String> = row.get("deleted_at");
        Ok(Notebook {
            id: Self::parse_uuid(&row.get::<String, _>("id"))?,
            workspace_id: Self::parse_uuid(&row.get::<String, _>("workspace_id"))?,
            project_id: project_id.as_deref().map(Self::parse_uuid).transpose()?,
            title: row.get("title"),
            icon: row.get("icon"),
            color: row.get("color"),
            position: row.get("position"),
            is_documentation: row.get::<i64, _>("is_documentation") != 0,
            created_at: Self::parse_dt(&row.get::<String, _>("created_at"))?,
            updated_at: Self::parse_dt(&row.get::<String, _>("updated_at"))?,
            deleted_at: deleted_at.as_deref().map(Self::parse_dt).transpose()?,
        })
    }

    fn map_section(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Section> {
        let deleted_at: Option<String> = row.get("deleted_at");
        Ok(Section {
            id: Self::parse_uuid(&row.get::<String, _>("id"))?,
            notebook_id: Self::parse_uuid(&row.get::<String, _>("notebook_id"))?,
            title: row.get("title"),
            color: row.get("color"),
            position: row.get("position"),
            created_at: Self::parse_dt(&row.get::<String, _>("created_at"))?,
            updated_at: Self::parse_dt(&row.get::<String, _>("updated_at"))?,
            deleted_at: deleted_at.as_deref().map(Self::parse_dt).transpose()?,
        })
    }

    fn map_page(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Page> {
        let parent_id: Option<String> = row.get("parent_page_id");
        let folder_id: Option<String> = row.get("folder_id");
        let deleted_at: Option<String> = row.get("deleted_at");
        let kind_str: String = row.get("kind");
        Ok(Page {
            id: Self::parse_uuid(&row.get::<String, _>("id"))?,
            section_id: Self::parse_uuid(&row.get::<String, _>("section_id"))?,
            parent_page_id: parent_id.as_deref().map(Self::parse_uuid).transpose()?,
            folder_id: folder_id.as_deref().map(Self::parse_uuid).transpose()?,
            title: row.get("title"),
            slug: row.get("slug"),
            content_md: row.get("content_md"),
            kind: if kind_str == "doc" { PageKind::Doc } else { PageKind::Note },
            position: row.get("position"),
            is_pinned: row.get::<i64, _>("is_pinned") != 0,
            created_at: Self::parse_dt(&row.get::<String, _>("created_at"))?,
            updated_at: Self::parse_dt(&row.get::<String, _>("updated_at"))?,
            deleted_at: deleted_at.as_deref().map(Self::parse_dt).transpose()?,
        })
    }
}

#[async_trait]
impl NoteRepository for SqliteNoteRepository {
    async fn create_notebook(&self, nb: &Notebook) -> DomainResult<Notebook> {
        sqlx::query(
            "INSERT INTO notebooks (id, workspace_id, project_id, title, icon, color, position, is_documentation, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(nb.id.to_string())
        .bind(nb.workspace_id.to_string())
        .bind(nb.project_id.map(|u| u.to_string()))
        .bind(&nb.title)
        .bind(&nb.icon)
        .bind(&nb.color)
        .bind(nb.position)
        .bind(if nb.is_documentation { 1 } else { 0 })
        .bind(nb.created_at.to_rfc3339())
        .bind(nb.updated_at.to_rfc3339())
        .bind(nb.deleted_at.map(|d| d.to_rfc3339()))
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
        rows.iter().map(Self::map_notebook).collect()
    }

    async fn soft_delete_notebook(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE notebooks SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_section(&self, sec: &Section) -> DomainResult<Section> {
        sqlx::query(
            "INSERT INTO sections (id, notebook_id, title, color, position, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(sec.id.to_string())
        .bind(sec.notebook_id.to_string())
        .bind(&sec.title)
        .bind(&sec.color)
        .bind(sec.position)
        .bind(sec.created_at.to_rfc3339())
        .bind(sec.updated_at.to_rfc3339())
        .bind(sec.deleted_at.map(|d| d.to_rfc3339()))
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(sec.clone())
    }

    async fn list_sections(&self, notebook_id: Uuid) -> DomainResult<Vec<Section>> {
        let rows = sqlx::query(
            "SELECT * FROM sections WHERE notebook_id = ? AND deleted_at IS NULL ORDER BY position ASC, created_at ASC",
        )
        .bind(notebook_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        rows.iter().map(Self::map_section).collect()
    }

    async fn soft_delete_section(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE sections SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_page(&self, page: &Page) -> DomainResult<Page> {
        sqlx::query(
            "INSERT INTO pages (id, section_id, parent_page_id, folder_id, title, slug, content_md, kind, position, is_pinned, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(page.id.to_string())
        .bind(page.section_id.to_string())
        .bind(page.parent_page_id.map(|u| u.to_string()))
        .bind(page.folder_id.map(|u| u.to_string()))
        .bind(&page.title)
        .bind(&page.slug)
        .bind(&page.content_md)
        .bind(if page.kind == PageKind::Doc { "doc" } else { "note" })
        .bind(page.position)
        .bind(if page.is_pinned { 1 } else { 0 })
        .bind(page.created_at.to_rfc3339())
        .bind(page.updated_at.to_rfc3339())
        .bind(page.deleted_at.map(|d| d.to_rfc3339()))
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(page.clone())
    }

    async fn list_pages(&self, section_id: Uuid) -> DomainResult<Vec<Page>> {
        let rows = sqlx::query(
            "SELECT * FROM pages WHERE section_id = ? AND deleted_at IS NULL ORDER BY is_pinned DESC, position ASC, updated_at DESC",
        )
        .bind(section_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        rows.iter().map(Self::map_page).collect()
    }

    async fn find_page(&self, id: Uuid) -> DomainResult<Option<Page>> {
        let row = sqlx::query("SELECT * FROM pages WHERE id = ? AND deleted_at IS NULL")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        row.as_ref().map(Self::map_page).transpose()
    }

    async fn update_page(&self, page: &Page) -> DomainResult<Page> {
        sqlx::query(
            "UPDATE pages SET title = ?, slug = ?, content_md = ?, section_id = ?, folder_id = ?, is_pinned = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&page.title)
        .bind(&page.slug)
        .bind(&page.content_md)
        .bind(page.section_id.to_string())
        .bind(page.folder_id.map(|u| u.to_string()))
        .bind(if page.is_pinned { 1 } else { 0 })
        .bind(page.updated_at.to_rfc3339())
        .bind(page.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(page.clone())
    }

    async fn soft_delete_page(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE pages SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_revision(&self, rev: &PageRevision) -> DomainResult<PageRevision> {
        sqlx::query(
            "INSERT INTO page_revisions (id, page_id, content_md, summary, created_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(rev.id.to_string())
        .bind(rev.page_id.to_string())
        .bind(&rev.content_md)
        .bind(&rev.summary)
        .bind(rev.created_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rev.clone())
    }

    async fn list_revisions(&self, page_id: Uuid) -> DomainResult<Vec<PageRevision>> {
        let rows = sqlx::query(
            "SELECT * FROM page_revisions WHERE page_id = ? ORDER BY created_at DESC LIMIT 30",
        )
        .bind(page_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;

        rows.iter()
            .map(|row| {
                Ok(PageRevision {
                    id: Self::parse_uuid(&row.get::<String, _>("id"))?,
                    page_id: Self::parse_uuid(&row.get::<String, _>("page_id"))?,
                    content_md: row.get("content_md"),
                    summary: row.get("summary"),
                    created_at: Self::parse_dt(&row.get::<String, _>("created_at"))?,
                })
            })
            .collect()
    }
}
