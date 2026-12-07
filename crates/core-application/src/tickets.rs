use std::sync::Arc;

use chrono::{DateTime, Utc};
use core_domain::entities::ticket::{
    KanbanColumn, Priority, StatusCategory, Ticket, TicketType, TimeCategory, TimeEntry,
};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::{ProjectRepository, TicketRepository};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateColumnInput {
    pub project_id: Uuid,
    pub name: String,
    pub status_category: Option<StatusCategory>,
    pub wip_limit: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTicketInput {
    pub project_id: Uuid,
    pub folder_id: Option<Uuid>,
    pub title: String,
    pub description_md: Option<String>,
    pub ticket_type: Option<TicketType>,
    pub priority: Option<Priority>,
    pub column_id: Option<Uuid>,
    pub source_page_id: Option<Uuid>,
    pub start_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub estimated_minutes: Option<i32>,
    pub remaining_minutes: Option<i32>,
    pub is_milestone: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTicketInput {
    pub title: Option<String>,
    pub description_md: Option<String>,
    pub ticket_type: Option<TicketType>,
    pub priority: Option<Priority>,
    pub column_id: Option<Uuid>,
    pub kanban_position: Option<i32>,
    #[serde(default, deserialize_with = "crate::folders::deserialize_double_option")]
    pub folder_id: Option<Option<Uuid>>,
    pub start_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub estimated_minutes: Option<i32>,
    #[serde(default, deserialize_with = "crate::folders::deserialize_double_option")]
    pub remaining_minutes: Option<Option<i32>>,
    pub progress_percent: Option<u8>,
    pub is_milestone: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogTimeInput {
    pub ticket_id: Uuid,
    pub category: TimeCategory,
    pub duration_minutes: i32,
    pub note: Option<String>,
}

/// Service applicatif unifié pour le Ticketing, le Kanban et les temps passés.
pub struct TicketService {
    ticket_repo: Arc<dyn TicketRepository>,
    project_repo: Arc<dyn ProjectRepository>,
}

impl TicketService {
    pub fn new(
        ticket_repo: Arc<dyn TicketRepository>,
        project_repo: Arc<dyn ProjectRepository>,
    ) -> Self {
        Self {
            ticket_repo,
            project_repo,
        }
    }

    /// Retourne les colonnes d'un projet en créant les 5 colonnes Kanban standards si aucune n'existe.
    pub async fn ensure_and_list_columns(&self, project_id: Uuid) -> DomainResult<Vec<KanbanColumn>> {
        let existing = self.ticket_repo.list_columns(project_id).await?;
        if !existing.is_empty() {
            return Ok(existing);
        }

        let defaults = [
            ("Backlog", StatusCategory::Todo, None, 0),
            ("À faire", StatusCategory::Todo, Some(8), 1),
            ("En cours", StatusCategory::InProgress, Some(4), 2),
            ("Revue", StatusCategory::InProgress, Some(3), 3),
            ("Terminé", StatusCategory::Done, None, 4),
        ];

        let mut created = Vec::with_capacity(defaults.len());
        for (name, category, wip, pos) in defaults {
            let col = KanbanColumn {
                id: Uuid::now_v7(),
                project_id,
                name: name.to_string(),
                status_category: category,
                wip_limit: wip,
                position: pos,
            };
            created.push(self.ticket_repo.create_column(&col).await?);
        }
        Ok(created)
    }

    pub async fn create_column(&self, input: CreateColumnInput) -> DomainResult<KanbanColumn> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(DomainError::Validation("Le nom de la colonne ne peut pas être vide.".into()));
        }
        let existing = self.ticket_repo.list_columns(input.project_id).await?;
        let col = KanbanColumn {
            id: Uuid::now_v7(),
            project_id: input.project_id,
            name,
            status_category: input.status_category.unwrap_or(StatusCategory::Todo),
            wip_limit: input.wip_limit,
            position: existing.len() as i32,
        };
        self.ticket_repo.create_column(&col).await
    }

    pub async fn list_tickets(&self, project_id: Uuid) -> DomainResult<Vec<Ticket>> {
        self.ticket_repo.list_tickets(project_id).await
    }

    pub async fn list_archived_tickets(&self, project_id: Uuid) -> DomainResult<Vec<Ticket>> {
        self.ticket_repo.list_archived_tickets(project_id).await
    }

    pub async fn restore_ticket(&self, id: Uuid) -> DomainResult<()> {
        self.ticket_repo.restore_ticket(id).await
    }

    pub async fn create_ticket(&self, input: CreateTicketInput) -> DomainResult<Ticket> {
        let title = input.title.trim().to_string();
        if title.is_empty() {
            return Err(DomainError::Validation("Le titre du ticket ne peut pas être vide.".into()));
        }

        let project = self
            .project_repo
            .find_by_id(input.project_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Projet {} introuvable.", input.project_id)))?;

        let columns = self.ensure_and_list_columns(project.id).await?;
        let column_id = input
            .column_id
            .unwrap_or_else(|| columns.first().map(|c| c.id).unwrap_or_else(Uuid::now_v7));

        let seq = self.ticket_repo.count_project_tickets(project.id).await? + 1;
        let code = format!("{}-{}", project.key, seq);
        let now = Utc::now();

        let ticket = Ticket {
            id: Uuid::now_v7(),
            project_id: project.id,
            folder_id: input.folder_id,
            code,
            title,
            description_md: input.description_md.unwrap_or_default(),
            ticket_type: input.ticket_type.unwrap_or(TicketType::Task),
            priority: input.priority.unwrap_or(Priority::Medium),
            column_id,
            kanban_position: seq as i32,
            source_page_id: input.source_page_id,
            start_date: input.start_date,
            due_date: input.due_date,
            estimated_minutes: input.estimated_minutes,
            remaining_minutes: input.remaining_minutes,
            progress_percent: 0,
            is_milestone: input.is_milestone.unwrap_or(false),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        self.ticket_repo.create_ticket(&ticket).await
    }

    pub async fn update_ticket(&self, id: Uuid, input: UpdateTicketInput) -> DomainResult<Ticket> {
        let mut ticket = self
            .ticket_repo
            .find_ticket(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("Ticket {id} introuvable.")))?;

        if let Some(title) = input.title {
            let trimmed = title.trim().to_string();
            if trimmed.is_empty() {
                return Err(DomainError::Validation("Le titre du ticket ne peut pas être vide.".into()));
            }
            ticket.title = trimmed;
        }
        if let Some(desc) = input.description_md {
            ticket.description_md = desc;
        }
        if let Some(tt) = input.ticket_type {
            ticket.ticket_type = tt;
        }
        if let Some(prio) = input.priority {
            ticket.priority = prio;
        }
        if let Some(col) = input.column_id {
            ticket.column_id = col;
        }
        if let Some(pos) = input.kanban_position {
            ticket.kanban_position = pos;
        }
        if let Some(next_folder) = input.folder_id {
            ticket.folder_id = next_folder;
        }
        if input.start_date.is_some() {
            ticket.start_date = input.start_date;
        }
        if input.due_date.is_some() {
            ticket.due_date = input.due_date;
        }
        if input.estimated_minutes.is_some() {
            ticket.estimated_minutes = input.estimated_minutes;
        }
        if let Some(next_raf) = input.remaining_minutes {
            ticket.remaining_minutes = next_raf.map(|m| m.max(0));
        }
        if let Some(progress) = input.progress_percent {
            ticket.progress_percent = progress.min(100);
        }
        if let Some(milestone) = input.is_milestone {
            ticket.is_milestone = milestone;
        }
        ticket.updated_at = Utc::now();

        self.ticket_repo.update_ticket(&ticket).await
    }

    pub async fn delete_ticket(&self, id: Uuid) -> DomainResult<()> {
        self.ticket_repo.soft_delete_ticket(id).await
    }

    pub async fn log_time(&self, input: LogTimeInput) -> DomainResult<TimeEntry> {
        if input.duration_minutes <= 0 {
            return Err(DomainError::Validation(
                "La durée enregistrée doit être strictement positive (en minutes).".into(),
            ));
        }
        let entry = TimeEntry {
            id: Uuid::now_v7(),
            ticket_id: input.ticket_id,
            category: input.category,
            duration_minutes: input.duration_minutes,
            note: input.note.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
            logged_at: Utc::now(),
        };
        self.ticket_repo.create_time_entry(&entry).await
    }

    pub async fn list_time_entries(&self, ticket_id: Uuid) -> DomainResult<Vec<TimeEntry>> {
        self.ticket_repo.list_time_entries(ticket_id).await
    }
}
