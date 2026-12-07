use async_trait::async_trait;
use chrono::Utc;
use core_domain::entities::ticket::{
    DependencyType, KanbanColumn, Priority, StatusCategory, TaskDependency, Ticket, TicketType,
    TimeCategory, TimeEntry,
};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::TicketRepository;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct PostgresTicketRepository {
    pool: PgPool,
}

impl PostgresTicketRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn err(e: impl ToString) -> DomainError {
        DomainError::Infrastructure {
            provider: "postgres".into(),
            message: e.to_string(),
        }
    }

    fn status_to_str(cat: StatusCategory) -> &'static str {
        match cat {
            StatusCategory::Todo => "todo",
            StatusCategory::InProgress => "in_progress",
            StatusCategory::Done => "done",
        }
    }

    fn str_to_status(s: &str) -> StatusCategory {
        match s {
            "in_progress" => StatusCategory::InProgress,
            "done" => StatusCategory::Done,
            _ => StatusCategory::Todo,
        }
    }

    fn ticket_type_to_str(t: TicketType) -> &'static str {
        match t {
            TicketType::Feature => "feature",
            TicketType::Bug => "bug",
            TicketType::Support => "support",
            TicketType::TechDebt => "tech_debt",
            TicketType::Task => "task",
            TicketType::Milestone => "milestone",
        }
    }

    fn str_to_ticket_type(s: &str) -> TicketType {
        match s {
            "feature" => TicketType::Feature,
            "bug" => TicketType::Bug,
            "support" => TicketType::Support,
            "tech_debt" => TicketType::TechDebt,
            "milestone" => TicketType::Milestone,
            _ => TicketType::Task,
        }
    }

    fn priority_to_str(p: Priority) -> &'static str {
        match p {
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
            Priority::Critical => "critical",
        }
    }

    fn str_to_priority(s: &str) -> Priority {
        match s {
            "low" => Priority::Low,
            "high" => Priority::High,
            "critical" => Priority::Critical,
            _ => Priority::Medium,
        }
    }

    fn time_cat_to_str(c: TimeCategory) -> &'static str {
        match c {
            TimeCategory::Dev => "dev",
            TimeCategory::Support => "support",
            TimeCategory::Architecture => "architecture",
            TimeCategory::Meeting => "meeting",
            TimeCategory::Doc => "doc",
        }
    }

    fn str_to_time_cat(s: &str) -> TimeCategory {
        match s {
            "support" => TimeCategory::Support,
            "architecture" => TimeCategory::Architecture,
            "meeting" => TimeCategory::Meeting,
            "doc" => TimeCategory::Doc,
            _ => TimeCategory::Dev,
        }
    }

    fn map_column(row: &sqlx::postgres::PgRow) -> KanbanColumn {
        let cat_str: String = row.get("status_category");
        KanbanColumn {
            id: row.get("id"),
            project_id: row.get("project_id"),
            name: row.get("name"),
            status_category: Self::str_to_status(&cat_str),
            wip_limit: row.get("wip_limit"),
            position: row.get("position"),
        }
    }

    fn map_ticket(row: &sqlx::postgres::PgRow) -> Ticket {
        let tt: String = row.get("ticket_type");
        let prio: String = row.get("priority");
        let progress: i32 = row.get("progress_percent");

        Ticket {
            id: row.get("id"),
            project_id: row.get("project_id"),
            folder_id: row.try_get("folder_id").ok().flatten(),
            code: row.get("code"),
            title: row.get("title"),
            description_md: row.get("description_md"),
            ticket_type: Self::str_to_ticket_type(&tt),
            priority: Self::str_to_priority(&prio),
            column_id: row.get("column_id"),
            kanban_position: row.get("kanban_position"),
            source_page_id: row.get("source_page_id"),
            start_date: row.get("start_date"),
            due_date: row.get("due_date"),
            estimated_minutes: row.get("estimated_minutes"),
            remaining_minutes: row.try_get("remaining_minutes").ok().flatten(),
            progress_percent: progress.clamp(0, 100) as u8,
            is_milestone: row.get("is_milestone"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            deleted_at: row.get("deleted_at"),
        }
    }
}

#[async_trait]
impl TicketRepository for PostgresTicketRepository {
    async fn list_columns(&self, project_id: Uuid) -> DomainResult<Vec<KanbanColumn>> {
        let rows = sqlx::query(
            "SELECT * FROM kanban_columns WHERE project_id = $1 ORDER BY position ASC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_column).collect())
    }

    async fn create_column(&self, col: &KanbanColumn) -> DomainResult<KanbanColumn> {
        sqlx::query(
            "INSERT INTO kanban_columns (id, project_id, name, status_category, wip_limit, position)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(col.id)
        .bind(col.project_id)
        .bind(&col.name)
        .bind(Self::status_to_str(col.status_category))
        .bind(col.wip_limit)
        .bind(col.position)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(col.clone())
    }

    async fn list_tickets(&self, project_id: Uuid) -> DomainResult<Vec<Ticket>> {
        let rows = sqlx::query(
            "SELECT * FROM tickets WHERE project_id = $1 AND deleted_at IS NULL ORDER BY kanban_position ASC, created_at DESC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_ticket).collect())
    }

    async fn list_archived_tickets(&self, project_id: Uuid) -> DomainResult<Vec<Ticket>> {
        let rows = sqlx::query(
            "SELECT * FROM tickets WHERE project_id = $1 AND deleted_at IS NOT NULL ORDER BY deleted_at DESC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(rows.iter().map(Self::map_ticket).collect())
    }

    async fn find_ticket(&self, id: Uuid) -> DomainResult<Option<Ticket>> {
        let row = sqlx::query("SELECT * FROM tickets WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(row.as_ref().map(Self::map_ticket))
    }

    async fn count_project_tickets(&self, project_id: Uuid) -> DomainResult<i64> {
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM tickets WHERE project_id = $1")
            .bind(project_id)
            .fetch_one(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(row.get::<i64, _>("cnt"))
    }

    async fn create_ticket(&self, t: &Ticket) -> DomainResult<Ticket> {
        sqlx::query(
            "INSERT INTO tickets (
                id, project_id, folder_id, code, title, description_md, ticket_type, priority,
                column_id, kanban_position, source_page_id, start_date, due_date,
                estimated_minutes, remaining_minutes, progress_percent, is_milestone, created_at, updated_at, deleted_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)",
        )
        .bind(t.id)
        .bind(t.project_id)
        .bind(t.folder_id)
        .bind(&t.code)
        .bind(&t.title)
        .bind(&t.description_md)
        .bind(Self::ticket_type_to_str(t.ticket_type))
        .bind(Self::priority_to_str(t.priority))
        .bind(t.column_id)
        .bind(t.kanban_position)
        .bind(t.source_page_id)
        .bind(t.start_date)
        .bind(t.due_date)
        .bind(t.estimated_minutes)
        .bind(t.remaining_minutes)
        .bind(i32::from(t.progress_percent))
        .bind(t.is_milestone)
        .bind(t.created_at)
        .bind(t.updated_at)
        .bind(t.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(t.clone())
    }

    async fn update_ticket(&self, t: &Ticket) -> DomainResult<Ticket> {
        sqlx::query(
            "UPDATE tickets SET
                title = $1, description_md = $2, ticket_type = $3, priority = $4,
                column_id = $5, kanban_position = $6, folder_id = $7, start_date = $8, due_date = $9,
                estimated_minutes = $10, remaining_minutes = $11, progress_percent = $12, is_milestone = $13, updated_at = $14
             WHERE id = $15",
        )
        .bind(&t.title)
        .bind(&t.description_md)
        .bind(Self::ticket_type_to_str(t.ticket_type))
        .bind(Self::priority_to_str(t.priority))
        .bind(t.column_id)
        .bind(t.kanban_position)
        .bind(t.folder_id)
        .bind(t.start_date)
        .bind(t.due_date)
        .bind(t.estimated_minutes)
        .bind(t.remaining_minutes)
        .bind(i32::from(t.progress_percent))
        .bind(t.is_milestone)
        .bind(t.updated_at)
        .bind(t.id)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(t.clone())
    }

    async fn soft_delete_ticket(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now();
        sqlx::query("UPDATE tickets SET deleted_at = $1, updated_at = $1 WHERE id = $2")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn restore_ticket(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now();
        sqlx::query("UPDATE tickets SET deleted_at = NULL, updated_at = $1 WHERE id = $2")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_time_entry(&self, entry: &TimeEntry) -> DomainResult<TimeEntry> {
        sqlx::query(
            "INSERT INTO time_entries (id, ticket_id, category, duration_minutes, note, logged_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(entry.id)
        .bind(entry.ticket_id)
        .bind(Self::time_cat_to_str(entry.category))
        .bind(entry.duration_minutes)
        .bind(&entry.note)
        .bind(entry.logged_at)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(entry.clone())
    }

    async fn list_time_entries(&self, ticket_id: Uuid) -> DomainResult<Vec<TimeEntry>> {
        let rows = sqlx::query(
            "SELECT * FROM time_entries WHERE ticket_id = $1 ORDER BY logged_at DESC",
        )
        .bind(ticket_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;

        Ok(rows
            .iter()
            .map(|row| {
                let cat: String = row.get("category");
                TimeEntry {
                    id: row.get("id"),
                    ticket_id: row.get("ticket_id"),
                    category: Self::str_to_time_cat(&cat),
                    duration_minutes: row.get("duration_minutes"),
                    note: row.get("note"),
                    logged_at: row.get("logged_at"),
                }
            })
            .collect())
    }

    async fn list_dependencies(&self, project_id: Uuid) -> DomainResult<Vec<TaskDependency>> {
        let rows = sqlx::query(
            "SELECT d.* FROM task_dependencies d
             INNER JOIN tickets t ON t.id = d.predecessor_id
             WHERE t.project_id = $1 AND t.deleted_at IS NULL",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;

        Ok(rows
            .iter()
            .map(|row| {
                let dt: String = row.get("dependency_type");
                TaskDependency {
                    id: row.get("id"),
                    predecessor_id: row.get("predecessor_id"),
                    successor_id: row.get("successor_id"),
                    dependency_type: match dt.as_str() {
                        "SS" => DependencyType::SS,
                        "FF" => DependencyType::FF,
                        "SF" => DependencyType::SF,
                        _ => DependencyType::FS,
                    },
                    lag_minutes: row.get("lag_minutes"),
                }
            })
            .collect())
    }

    async fn create_dependency(&self, dep: &TaskDependency) -> DomainResult<TaskDependency> {
        let dt = match dep.dependency_type {
            DependencyType::FS => "FS",
            DependencyType::SS => "SS",
            DependencyType::FF => "FF",
            DependencyType::SF => "SF",
        };
        sqlx::query(
            "INSERT INTO task_dependencies (id, predecessor_id, successor_id, dependency_type, lag_minutes)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(dep.id)
        .bind(dep.predecessor_id)
        .bind(dep.successor_id)
        .bind(dt)
        .bind(dep.lag_minutes)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(dep.clone())
    }

    async fn delete_dependency(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM task_dependencies WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }
}
