use std::sync::Arc;

use core_domain::entities::common::{EntityType, SearchDocument};
use core_domain::entities::note::{Page, PageKind};
use core_domain::entities::ticket::Ticket;
use core_domain::error::DomainResult;
use core_domain::ports::repositories::{NoteRepository, ProjectRepository, TicketRepository};
use core_domain::ports::search::{SearchEngine, SearchHit, SearchQuery};
use uuid::Uuid;

/// Service applicatif centralisant l'indexation et la recherche full-text (Tantivy / Meilisearch).
pub struct SearchService {
    engine: Arc<dyn SearchEngine>,
    project_repo: Arc<dyn ProjectRepository>,
    note_repo: Arc<dyn NoteRepository>,
    ticket_repo: Arc<dyn TicketRepository>,
}

impl SearchService {
    pub fn new(
        engine: Arc<dyn SearchEngine>,
        project_repo: Arc<dyn ProjectRepository>,
        note_repo: Arc<dyn NoteRepository>,
        ticket_repo: Arc<dyn TicketRepository>,
    ) -> Self {
        Self {
            engine,
            project_repo,
            note_repo,
            ticket_repo,
        }
    }

    pub fn engine_name(&self) -> &'static str {
        self.engine.engine_name()
    }

    pub async fn index_page(&self, page: &Page) -> DomainResult<()> {
        let doc = SearchDocument {
            id: page.id,
            entity_type: if page.kind == PageKind::Doc {
                EntityType::Doc
            } else {
                EntityType::Note
            },
            project_id: None,
            code: None,
            title: page.title.clone(),
            body: page.content_md.clone(),
            tags: Vec::new(),
            updated_at: page.updated_at,
        };
        self.engine.index_document(&doc).await
    }

    pub async fn index_ticket(&self, ticket: &Ticket) -> DomainResult<()> {
        let doc = SearchDocument {
            id: ticket.id,
            entity_type: EntityType::Ticket,
            project_id: Some(ticket.project_id),
            code: Some(ticket.code.clone()),
            title: ticket.title.clone(),
            body: ticket.description_md.clone(),
            tags: Vec::new(),
            updated_at: ticket.updated_at,
        };
        self.engine.index_document(&doc).await
    }

    pub async fn delete_from_index(&self, id: Uuid) -> DomainResult<()> {
        self.engine.delete_document(id).await
    }

    pub async fn search(&self, query: SearchQuery) -> DomainResult<Vec<SearchHit>> {
        self.engine.search(&query).await
    }

    /// Reconstruit l'index complet depuis la base SQLite ou PostgreSQL (Notes, Docs et Tickets).
    pub async fn reindex_all(&self) -> DomainResult<usize> {
        let mut count = 0usize;

        for nb in self.note_repo.list_notebooks().await? {
            for sec in self.note_repo.list_sections(nb.id).await? {
                for page in self.note_repo.list_pages(sec.id).await? {
                    let _ = self.index_page(&page).await;
                    count += 1;
                }
            }
        }

        for proj in self.project_repo.list().await? {
            for ticket in self.ticket_repo.list_tickets(proj.id).await? {
                let _ = self.index_ticket(&ticket).await;
                count += 1;
            }
        }

        Ok(count)
    }
}
