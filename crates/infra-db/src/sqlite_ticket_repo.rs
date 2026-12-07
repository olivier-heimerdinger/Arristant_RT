use async_trait::async_trait;
use chrono::{DateTime, Utc};
use core_domain::entities::ticket::{
    DependencyType, KanbanColumn, Priority, StatusCategory, TaskDependency, Ticket, TicketType,
    TimeCategory, TimeEntry,
};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::TicketRepository;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

pub struct SqliteTicketRepository {
    pool: SqlitePool,
}

impl SqliteTicketRepository {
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

    fn map_column(row: &sqlx::sqlite::SqliteRow) -> DomainResult<KanbanColumn> {
        let cat_str: String = row.get("status_category");
        Ok(KanbanColumn {
            id: Self::parse_uuid(&row.get::<String, _>("id"))?,
            project_id: Self::parse_uuid(&row.get::<String, _>("project_id"))?,
            name: row.get("name"),
            status_category: Self::str_to_status(&cat_str),
            wip_limit: row.get("wip_limit"),
            position: row.get("position"),
        })
    }

    fn map_ticket(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Ticket> {
        let folder_id: Option<String> = row.try_get("folder_id").ok().flatten();
        let source_page_id: Option<String> = row.get("source_page_id");
        let start_date: Option<String> = row.get("start_date");
        let due_date: Option<String> = row.get("due_date");
        let deleted_at: Option<String> = row.get("deleted_at");
        let tt: String = row.get("ticket_type");
        let prio: String = row.get("priority");
        let progress: i64 = row.get("progress_percent");

        Ok(Ticket {
            id: Self::parse_uuid(&row.get::<String, _>("id"))?,
            project_id: Self::parse_uuid(&row.get::<String, _>("project_id"))?,
            folder_id: folder_id.as_deref().map(Self::parse_uuid).transpose()?,
            code: row.get("code"),
            title: row.get("title"),
            description_md: row.get("description_md"),
            ticket_type: Self::str_to_ticket_type(&tt),
            priority: Self::str_to_priority(&prio),
            column_id: Self::parse_uuid(&row.get::<String, _>("column_id"))?,
            kanban_position: row.get("kanban_position"),
            source_page_id: source_page_id.as_deref().map(Self::parse_uuid).transpose()?,
            start_date: start_date.as_deref().map(Self::parse_dt).transpose()?,
            due_date: due_date.as_deref().map(Self::parse_dt).transpose()?,
            estimated_minutes: row.get("estimated_minutes"),
            remaining_minutes: row.try_get("remaining_minutes").ok().flatten(),
            progress_percent: progress.clamp(0, 100) as u8,
            is_milestone: row.get::<i64, _>("is_milestone") != 0,
            created_at: Self::parse_dt(&row.get::<String, _>("created_at"))?,
            updated_at: Self::parse_dt(&row.get::<String, _>("updated_at"))?,
            deleted_at: deleted_at.as_deref().map(Self::parse_dt).transpose()?,
        })
    }
}

#[async_trait]
impl TicketRepository for SqliteTicketRepository {
    async fn list_columns(&self, project_id: Uuid) -> DomainResult<Vec<KanbanColumn>> {
        let rows = sqlx::query(
            "SELECT * FROM kanban_columns WHERE project_id = ? ORDER BY position ASC",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        rows.iter().map(Self::map_column).collect()
    }

    async fn create_column(&self, col: &KanbanColumn) -> DomainResult<KanbanColumn> {
        sqlx::query(
            "INSERT INTO kanban_columns (id, project_id, name, status_category, wip_limit, position)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(col.id.to_string())
        .bind(col.project_id.to_string())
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
            "SELECT * FROM tickets WHERE project_id = ? AND deleted_at IS NULL ORDER BY kanban_position ASC, created_at DESC",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        rows.iter().map(Self::map_ticket).collect()
    }

    async fn list_archived_tickets(&self, project_id: Uuid) -> DomainResult<Vec<Ticket>> {
        let rows = sqlx::query(
            "SELECT * FROM tickets WHERE project_id = ? AND deleted_at IS NOT NULL ORDER BY deleted_at DESC",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;
        rows.iter().map(Self::map_ticket).collect()
    }

    async fn find_ticket(&self, id: Uuid) -> DomainResult<Option<Ticket>> {
        let row = sqlx::query("SELECT * FROM tickets WHERE id = ? AND deleted_at IS NULL")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::err)?;
        row.as_ref().map(Self::map_ticket).transpose()
    }

    async fn count_project_tickets(&self, project_id: Uuid) -> DomainResult<i64> {
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM tickets WHERE project_id = ?")
            .bind(project_id.to_string())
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
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(t.id.to_string())
        .bind(t.project_id.to_string())
        .bind(t.folder_id.map(|u| u.to_string()))
        .bind(&t.code)
        .bind(&t.title)
        .bind(&t.description_md)
        .bind(Self::ticket_type_to_str(t.ticket_type))
        .bind(Self::priority_to_str(t.priority))
        .bind(t.column_id.to_string())
        .bind(t.kanban_position)
        .bind(t.source_page_id.map(|u| u.to_string()))
        .bind(t.start_date.map(|d| d.to_rfc3339()))
        .bind(t.due_date.map(|d| d.to_rfc3339()))
        .bind(t.estimated_minutes)
        .bind(t.remaining_minutes)
        .bind(i64::from(t.progress_percent))
        .bind(if t.is_milestone { 1 } else { 0 })
        .bind(t.created_at.to_rfc3339())
        .bind(t.updated_at.to_rfc3339())
        .bind(t.deleted_at.map(|d| d.to_rfc3339()))
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(t.clone())
    }

    async fn update_ticket(&self, t: &Ticket) -> DomainResult<Ticket> {
        sqlx::query(
            "UPDATE tickets SET
                title = ?, description_md = ?, ticket_type = ?, priority = ?,
                column_id = ?, kanban_position = ?, folder_id = ?, start_date = ?, due_date = ?,
                estimated_minutes = ?, remaining_minutes = ?, progress_percent = ?, is_milestone = ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(&t.title)
        .bind(&t.description_md)
        .bind(Self::ticket_type_to_str(t.ticket_type))
        .bind(Self::priority_to_str(t.priority))
        .bind(t.column_id.to_string())
        .bind(t.kanban_position)
        .bind(t.folder_id.map(|u| u.to_string()))
        .bind(t.start_date.map(|d| d.to_rfc3339()))
        .bind(t.due_date.map(|d| d.to_rfc3339()))
        .bind(t.estimated_minutes)
        .bind(t.remaining_minutes)
        .bind(i64::from(t.progress_percent))
        .bind(if t.is_milestone { 1 } else { 0 })
        .bind(t.updated_at.to_rfc3339())
        .bind(t.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(t.clone())
    }

    async fn soft_delete_ticket(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE tickets SET deleted_at = ?, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn restore_ticket(&self, id: Uuid) -> DomainResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE tickets SET deleted_at = NULL, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }

    async fn create_time_entry(&self, entry: &TimeEntry) -> DomainResult<TimeEntry> {
        sqlx::query(
            "INSERT INTO time_entries (id, ticket_id, category, duration_minutes, note, logged_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(entry.id.to_string())
        .bind(entry.ticket_id.to_string())
        .bind(Self::time_cat_to_str(entry.category))
        .bind(entry.duration_minutes)
        .bind(&entry.note)
        .bind(entry.logged_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(entry.clone())
    }

    async fn list_time_entries(&self, ticket_id: Uuid) -> DomainResult<Vec<TimeEntry>> {
        let rows = sqlx::query(
            "SELECT * FROM time_entries WHERE ticket_id = ? ORDER BY logged_at DESC",
        )
        .bind(ticket_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;

        rows.iter()
            .map(|row| {
                let cat: String = row.get("category");
                Ok(TimeEntry {
                    id: Self::parse_uuid(&row.get::<String, _>("id"))?,
                    ticket_id: Self::parse_uuid(&row.get::<String, _>("ticket_id"))?,
                    category: Self::str_to_time_cat(&cat),
                    duration_minutes: row.get("duration_minutes"),
                    note: row.get("note"),
                    logged_at: Self::parse_dt(&row.get::<String, _>("logged_at"))?,
                })
            })
            .collect()
    }

    async fn list_dependencies(&self, project_id: Uuid) -> DomainResult<Vec<TaskDependency>> {
        let rows = sqlx::query(
            "SELECT d.* FROM task_dependencies d
             INNER JOIN tickets t ON t.id = d.predecessor_id
             WHERE t.project_id = ? AND t.deleted_at IS NULL",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(Self::err)?;

        rows.iter()
            .map(|row| {
                let dt: String = row.get("dependency_type");
                Ok(TaskDependency {
                    id: Self::parse_uuid(&row.get::<String, _>("id"))?,
                    predecessor_id: Self::parse_uuid(&row.get::<String, _>("predecessor_id"))?,
                    successor_id: Self::parse_uuid(&row.get::<String, _>("successor_id"))?,
                    dependency_type: match dt.as_str() {
                        "SS" => DependencyType::SS,
                        "FF" => DependencyType::FF,
                        "SF" => DependencyType::SF,
                        _ => DependencyType::FS,
                    },
                    lag_minutes: row.get("lag_minutes"),
                })
            })
            .collect()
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
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(dep.id.to_string())
        .bind(dep.predecessor_id.to_string())
        .bind(dep.successor_id.to_string())
        .bind(dt)
        .bind(dep.lag_minutes)
        .execute(&self.pool)
        .await
        .map_err(Self::err)?;
        Ok(dep.clone())
    }

    async fn delete_dependency(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM task_dependencies WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(Self::err)?;
        Ok(())
    }
}
