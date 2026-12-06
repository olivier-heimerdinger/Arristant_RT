use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch};
use axum::{Json, Router};
use core_application::health::SystemHealth;
use core_application::notes::{
    CreateNotebookInput, CreatePageInput, CreateSectionInput, NoteService, UpdatePageInput,
};
use core_application::projects::{CreateProjectInput, ProjectService};
use core_application::tickets::{
    CreateColumnInput, CreateTicketInput, LogTimeInput, TicketService, UpdateTicketInput,
};
use core_domain::error::DomainError;
use serde::Deserialize;
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    project_service: Arc<ProjectService>,
    note_service: Arc<NoteService>,
    ticket_service: Arc<TicketService>,
    health: SystemHealth,
}

struct ApiError(DomainError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self.0 {
            DomainError::NotFound(_) => StatusCode::NOT_FOUND,
            DomainError::Validation(_) => StatusCode::BAD_REQUEST,
            DomainError::Conflict(_) => StatusCode::CONFLICT,
            DomainError::NotConfigured(_) => StatusCode::NOT_IMPLEMENTED,
            DomainError::Infrastructure { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(json!({ "error": self.0.to_string() }))).into_response()
    }
}

async fn get_health(State(state): State<AppState>) -> Json<SystemHealth> {
    Json(state.health.clone())
}

// --- Projets ---
async fn list_projects(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let projects = state.project_service.list_projects().await.map_err(ApiError)?;
    Ok(Json(json!(projects)))
}

async fn create_project(
    State(state): State<AppState>,
    Json(input): Json<CreateProjectInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let created = state.project_service.create_project(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(created))))
}

async fn delete_project(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.project_service.delete_project(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Notes (OneNote : Carnets -> Sections -> Pages -> Révisions) ---
async fn list_notebooks(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.note_service.list_notebooks().await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn create_notebook(
    State(state): State<AppState>,
    Json(input): Json<CreateNotebookInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let item = state.note_service.create_notebook(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(item))))
}

async fn delete_notebook(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.note_service.delete_notebook(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct NotebookQuery {
    notebook_id: Uuid,
}

async fn list_sections(
    State(state): State<AppState>,
    Query(q): Query<NotebookQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.note_service.list_sections(q.notebook_id).await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn create_section(
    State(state): State<AppState>,
    Json(input): Json<CreateSectionInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let item = state.note_service.create_section(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(item))))
}

async fn delete_section(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.note_service.delete_section(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SectionQuery {
    section_id: Uuid,
}

async fn list_pages(
    State(state): State<AppState>,
    Query(q): Query<SectionQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.note_service.list_pages(q.section_id).await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn create_page(
    State(state): State<AppState>,
    Json(input): Json<CreatePageInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let item = state.note_service.create_page(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(item))))
}

async fn update_page(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdatePageInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let item = state.note_service.update_page(id, input).await.map_err(ApiError)?;
    Ok(Json(json!(item)))
}

async fn delete_page(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.note_service.delete_page(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_page_revisions(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.note_service.list_revisions(id).await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

// --- Ticketing, Kanban & Temps passés ---
#[derive(Deserialize)]
struct ProjectQuery {
    project_id: Uuid,
}

async fn list_kanban_columns(
    State(state): State<AppState>,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let cols = state
        .ticket_service
        .ensure_and_list_columns(q.project_id)
        .await
        .map_err(ApiError)?;
    Ok(Json(json!(cols)))
}

async fn create_kanban_column(
    State(state): State<AppState>,
    Json(input): Json<CreateColumnInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let col = state.ticket_service.create_column(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(col))))
}

async fn list_tickets(
    State(state): State<AppState>,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.ticket_service.list_tickets(q.project_id).await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn create_ticket(
    State(state): State<AppState>,
    Json(input): Json<CreateTicketInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let item = state.ticket_service.create_ticket(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(item))))
}

async fn update_ticket(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTicketInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let item = state.ticket_service.update_ticket(id, input).await.map_err(ApiError)?;
    Ok(Json(json!(item)))
}

async fn delete_ticket(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.ticket_service.delete_ticket(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_time_entries(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state.ticket_service.list_time_entries(id).await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn log_time(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut input): Json<LogTimeInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    input.ticket_id = id;
    let entry = state.ticket_service.log_time(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(entry))))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./data/assistant_rt.db".to_string());

    if database_url.starts_with("sqlite:") && !database_url.contains(":memory:") {
        std::fs::create_dir_all("./data")?;
    }

    let repos = infra_db::connect_repositories(&database_url).await?;
    let search_engine = if std::env::var("MEILISEARCH_URL").is_ok() {
        "meilisearch (podman)"
    } else {
        "tantivy (embedded)"
    };
    let storage_backend = if std::env::var("RUSTFS_ENDPOINT").is_ok() {
        "rustfs (s3)"
    } else {
        "local-fs"
    };
    let stt_provider = std::env::var("STT_PROVIDER").unwrap_or_else(|_| "whisper (self-hosted)".into());
    let ai_provider = std::env::var("AI_PROVIDER").unwrap_or_else(|_| "ollama (local)".into());

    let state = AppState {
        project_service: Arc::new(ProjectService::new(repos.projects.clone())),
        note_service: Arc::new(NoteService::new(repos.notes)),
        ticket_service: Arc::new(TicketService::new(repos.tickets, repos.projects)),
        health: SystemHealth::ok(
            "webservice (axum)",
            repos.engine_name,
            search_engine,
            storage_backend,
            stt_provider,
            ai_provider,
        ),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/api/v1/health", get(get_health))
        .route("/api/v1/projects", get(list_projects).post(create_project))
        .route("/api/v1/projects/{id}", delete(delete_project))
        .route("/api/v1/notebooks", get(list_notebooks).post(create_notebook))
        .route("/api/v1/notebooks/{id}", delete(delete_notebook))
        .route("/api/v1/sections", get(list_sections).post(create_section))
        .route("/api/v1/sections/{id}", delete(delete_section))
        .route("/api/v1/pages", get(list_pages).post(create_page))
        .route("/api/v1/pages/{id}", patch(update_page).delete(delete_page))
        .route("/api/v1/pages/{id}/revisions", get(list_page_revisions))
        .route("/api/v1/kanban/columns", get(list_kanban_columns).post(create_kanban_column))
        .route("/api/v1/tickets", get(list_tickets).post(create_ticket))
        .route("/api/v1/tickets/{id}", patch(update_ticket).delete(delete_ticket))
        .route("/api/v1/tickets/{id}/time", get(list_time_entries).post(log_time))
        .with_state(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    tracing::info!("Assistant R.T. Webservice écoute sur http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
