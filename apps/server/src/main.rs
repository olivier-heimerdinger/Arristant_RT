use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch};
use axum::{Extension, Json, Router};
use base64::Engine as _;
use core_application::ai::{AiAssistantService, AiGenerateInput};
use core_application::files::{FileService, UpdateFileInput};
use core_application::folders::{CreateFolderInput, FolderService, UpdateFolderInput};
use core_application::gantt::{CreateDependencyInput, GanttService};
use core_application::health::SystemHealth;
use core_application::notes::{
    CreateNotebookInput, CreatePageInput, CreateSectionInput, NoteService, UpdatePageInput,
};
use core_application::projects::{CreateProjectInput, ProjectService, UpdateProjectInput};
use core_application::search::SearchService;
use core_application::tickets::{
    CreateColumnInput, CreateTicketInput, LogTimeInput, TicketService, UpdateTicketInput,
};
use core_application::workspaces::{CreateWorkspaceInput, WorkspaceService};
use core_domain::entities::common::EntityType;
use core_domain::error::DomainError;
use core_domain::ports::ai::AiProvider;
use core_domain::ports::search::{SearchEngine, SearchQuery};
use core_domain::ports::storage::BlobStorage;
use core_domain::ports::stt::SpeechToText;
use infra_ai::{AnthropicAdapter, OllamaAiAdapter, OpenAiAdapter};
use infra_search::{MeilisearchAdapter, TantivySearchAdapter};
use infra_storage::LocalFsStorage;
use infra_stt::{SherpaVoskSttAdapter, WhisperSttAdapter};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
struct AuthUser {
    authenticated: bool,
    auth_mode: String,
    username: String,
    display_name: Option<String>,
    email: Option<String>,
    groups: Vec<String>,
    is_admin: bool,
}

#[derive(Clone)]
struct AppState {
    workspace_service: Arc<WorkspaceService>,
    folder_service: Arc<FolderService>,
    file_service: Arc<FileService>,
    project_service: Arc<ProjectService>,
    note_service: Arc<NoteService>,
    ticket_service: Arc<TicketService>,
    gantt_service: Arc<GanttService>,
    search_service: Arc<SearchService>,
    ai_service: Arc<AiAssistantService>,
    storage: Arc<dyn BlobStorage>,
    auth_mode: String,
    health: SystemHealth,
}

fn header_str(req: &Request, name: &str) -> Option<String> {
    req.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

async fn forward_auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    let is_api = path.starts_with("/api/v1/");
    let is_health = path == "/api/v1/health";

    let remote_user = header_str(&req, "remote-user");
    let remote_name = header_str(&req, "remote-name");
    let remote_email = header_str(&req, "remote-email");
    let remote_groups = header_str(&req, "remote-groups")
        .map(|g| {
            g.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    if state.auth_mode == "forward_auth" && is_api && !is_health && remote_user.is_none() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Authentification requise (en-tête Remote-User Authelia manquant)." })),
        )
            .into_response();
    }

    let user = if let Some(username) = remote_user {
        let is_admin = remote_groups.iter().any(|g| {
            let gl = g.to_lowercase();
            gl == "admins" || gl == "admin" || gl == "rt"
        });
        AuthUser {
            authenticated: true,
            auth_mode: state.auth_mode.clone(),
            username,
            display_name: remote_name,
            email: remote_email,
            groups: remote_groups,
            is_admin,
        }
    } else {
        AuthUser {
            authenticated: false,
            auth_mode: state.auth_mode.clone(),
            username: "local-rt".to_string(),
            display_name: Some("Mode Local".to_string()),
            email: None,
            groups: Vec::new(),
            is_admin: true,
        }
    };

    req.extensions_mut().insert(user);
    next.run(req).await
}

async fn resolve_workspace_id(
    state: &AppState,
    user: &AuthUser,
    headers: &HeaderMap,
) -> Result<Uuid, ApiError> {
    let requested = headers
        .get("x-workspace-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| Uuid::parse_str(s.trim()).ok());

    state
        .workspace_service
        .resolve_active_workspace(
            &user.username,
            user.display_name.as_deref(),
            user.is_admin,
            requested,
        )
        .await
        .map_err(ApiError)
}

async fn get_auth_me(Extension(user): Extension<AuthUser>) -> Json<AuthUser> {
    Json(user)
}

async fn list_workspaces(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let spaces = state
        .workspace_service
        .ensure_and_list_for_user(&user.username, user.display_name.as_deref(), user.is_admin)
        .await
        .map_err(ApiError)?;
    Ok(Json(json!(spaces)))
}

async fn create_workspace(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(input): Json<CreateWorkspaceInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let created = state
        .workspace_service
        .create_workspace(&user.username, input)
        .await
        .map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(created))))
}

// --- Dossiers hiérarchiques ---
async fn list_folders(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let items = state.folder_service.list_folders(ws_id).await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn create_folder(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(input): Json<CreateFolderInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let item = state
        .folder_service
        .create_folder(ws_id, input)
        .await
        .map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(item))))
}

async fn update_folder(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateFolderInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let item = state.folder_service.update_folder(id, input).await.map_err(ApiError)?;
    Ok(Json(json!(item)))
}

async fn delete_folder(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.folder_service.delete_folder(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Fichiers stockés dans les dossiers ---
#[derive(Debug, Deserialize)]
struct UploadFileRequest {
    filename: String,
    mime_type: Option<String>,
    data_base64: String,
    folder_id: Option<Uuid>,
}

async fn list_files(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let items = state.file_service.list_files(ws_id).await.map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn upload_file(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(input): Json<UploadFileRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.data_base64.trim())
        .map_err(|e| ApiError(DomainError::Validation(format!("Fichier base64 invalide : {e}"))))?;

    let safe_name = sanitize_filename(&input.filename);
    let key = format!("{}_{}", Uuid::now_v7(), safe_name);
    let mime = input
        .mime_type
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| mime_from_key(&safe_name).to_string());

    state.storage.put(&key, &bytes, &mime).await.map_err(ApiError)?;
    let stored = state
        .file_service
        .register_file(ws_id, input.folder_id, input.filename, mime, bytes.len() as i64, key)
        .await
        .map_err(ApiError)?;

    Ok((StatusCode::CREATED, Json(json!(stored))))
}

async fn update_file(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateFileInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let updated = state.file_service.update_file(id, input).await.map_err(ApiError)?;
    Ok(Json(json!(updated)))
}

async fn delete_file(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if let Ok(Some(existing)) = state.file_service.find_file(id).await {
        let _ = state.storage.delete(&existing.storage_key).await;
    }
    state.file_service.delete_file(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateProjectInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let updated = state.project_service.update_project(id, input).await.map_err(ApiError)?;
    Ok(Json(json!(updated)))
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
async fn list_projects(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let projects = state
        .project_service
        .list_projects_in_workspace(ws_id)
        .await
        .map_err(ApiError)?;
    Ok(Json(json!(projects)))
}

async fn create_project(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(input): Json<CreateProjectInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let created = state
        .project_service
        .create_project_in_workspace(ws_id, input)
        .await
        .map_err(ApiError)?;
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
async fn list_notebooks(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let items = state
        .note_service
        .list_notebooks_in_workspace(ws_id)
        .await
        .map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn create_notebook(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(input): Json<CreateNotebookInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let ws_id = resolve_workspace_id(&state, &user, &headers).await?;
    let item = state
        .note_service
        .create_notebook_in_workspace(ws_id, input)
        .await
        .map_err(ApiError)?;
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
    let _ = state.search_service.index_page(&item).await;
    Ok((StatusCode::CREATED, Json(json!(item))))
}

async fn update_page(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdatePageInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let item = state.note_service.update_page(id, input).await.map_err(ApiError)?;
    let _ = state.search_service.index_page(&item).await;
    Ok(Json(json!(item)))
}

async fn delete_page(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.note_service.delete_page(id).await.map_err(ApiError)?;
    let _ = state.search_service.delete_from_index(id).await;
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

async fn list_archived_tickets(
    State(state): State<AppState>,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let items = state
        .ticket_service
        .list_archived_tickets(q.project_id)
        .await
        .map_err(ApiError)?;
    Ok(Json(json!(items)))
}

async fn restore_ticket(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.ticket_service.restore_ticket(id).await.map_err(ApiError)?;
    let _ = state.search_service.reindex_all().await;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_ticket(
    State(state): State<AppState>,
    Json(input): Json<CreateTicketInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let item = state.ticket_service.create_ticket(input).await.map_err(ApiError)?;
    let _ = state.search_service.index_ticket(&item).await;
    Ok((StatusCode::CREATED, Json(json!(item))))
}

async fn update_ticket(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTicketInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let item = state.ticket_service.update_ticket(id, input).await.map_err(ApiError)?;
    let _ = state.search_service.index_ticket(&item).await;
    Ok(Json(json!(item)))
}

async fn delete_ticket(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.ticket_service.delete_ticket(id).await.map_err(ApiError)?;
    let _ = state.search_service.delete_from_index(id).await;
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

// --- Recherche Full-Text (Meilisearch / Embarqué) ---
#[derive(Deserialize)]
struct SearchParams {
    q: String,
    entity_type: Option<String>,
    project_id: Option<Uuid>,
    limit: Option<usize>,
}

async fn search_all(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entity_types = params.entity_type.as_deref().map(|t| match t {
        "note" => vec![EntityType::Note],
        "doc" => vec![EntityType::Doc],
        "ticket" => vec![EntityType::Ticket],
        _ => Vec::new(),
    });

    let hits = state
        .search_service
        .search(SearchQuery {
            query: params.q,
            entity_types,
            project_id: params.project_id,
            limit: params.limit.unwrap_or(20),
        })
        .await
        .map_err(ApiError)?;

    Ok(Json(json!(hits)))
}

async fn reindex_search(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let count = state.search_service.reindex_all().await.map_err(ApiError)?;
    Ok(Json(json!({ "indexed": count, "engine": state.search_service.engine_name() })))
}

// --- Planification MS Project / Gantt ---
async fn get_gantt_schedule(
    State(state): State<AppState>,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let schedule = state.gantt_service.get_schedule(q.project_id).await.map_err(ApiError)?;
    Ok(Json(json!(schedule)))
}

async fn create_task_dependency(
    State(state): State<AppState>,
    Json(input): Json<CreateDependencyInput>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let dep = state.gantt_service.create_dependency(input).await.map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(json!(dep))))
}

async fn delete_task_dependency(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.gantt_service.delete_dependency(id).await.map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Dictée Vocale (STT) & Assistant IA ---
#[derive(Deserialize)]
struct SttTranscribeRequest {
    audio_base64: String,
    language: Option<String>,
}

async fn ai_generate(
    State(state): State<AppState>,
    Json(input): Json<AiGenerateInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let draft = state.ai_service.generate_draft(input).await.map_err(ApiError)?;
    Ok(Json(json!(draft)))
}

async fn stt_transcribe(
    State(state): State<AppState>,
    Json(input): Json<SttTranscribeRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.audio_base64.trim())
        .map_err(|e| ApiError(DomainError::Validation(format!("Audio base64 invalide : {e}"))))?;
    let lang = input.language.unwrap_or_else(|| "fr".to_string());
    let result = state.ai_service.transcribe(&bytes, &lang).await.map_err(ApiError)?;
    Ok(Json(json!(result)))
}

// --- Pièces jointes (Images PNG/JPG/WebP/GIF & SVG via BlobStorage) ---
#[derive(Deserialize)]
struct UploadAttachmentRequest {
    filename: String,
    mime_type: String,
    data_base64: String,
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if cleaned.is_empty() { "fichier.bin".to_string() } else { cleaned }
}

fn mime_from_key(key: &str) -> &'static str {
    let lower = key.to_lowercase();
    if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".pdf") {
        "application/pdf"
    } else if lower.ends_with(".txt") || lower.ends_with(".log") {
        "text/plain; charset=utf-8"
    } else if lower.ends_with(".md") {
        "text/markdown; charset=utf-8"
    } else if lower.ends_with(".csv") {
        "text/csv; charset=utf-8"
    } else if lower.ends_with(".json") {
        "application/json"
    } else if lower.ends_with(".html") || lower.ends_with(".htm") {
        "text/html; charset=utf-8"
    } else if lower.ends_with(".zip") {
        "application/zip"
    } else {
        "application/octet-stream"
    }
}

async fn upload_attachment(
    State(state): State<AppState>,
    Json(input): Json<UploadAttachmentRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.data_base64.trim())
        .map_err(|e| ApiError(DomainError::Validation(format!("Fichier base64 invalide : {e}"))))?;

    let safe_name = sanitize_filename(&input.filename);
    let key = format!("{}_{}", Uuid::now_v7(), safe_name);
    state
        .storage
        .put(&key, &bytes, &input.mime_type)
        .await
        .map_err(ApiError)?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "key": key,
            "filename": safe_name,
            "mime_type": input.mime_type,
            "url": format!("/api/v1/attachments/{key}")
        })),
    ))
}

async fn get_attachment(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Response, ApiError> {
    if key.contains("..") || key.contains('/') || key.contains('\\') {
        return Err(ApiError(DomainError::Validation("Clé de pièce jointe invalide.".into())));
    }
    let bytes = state.storage.get(&key).await.map_err(|_| {
        ApiError(DomainError::NotFound(format!("Pièce jointe '{key}' introuvable.")))
    })?;
    let mime = mime_from_key(&key);
    Ok(([(header::CONTENT_TYPE, mime)], bytes).into_response())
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
    let search_engine_impl: Arc<dyn SearchEngine> = if let Ok(meili_url) = std::env::var("MEILISEARCH_URL") {
        let api_key = std::env::var("MEILISEARCH_API_KEY").ok();
        let adapter = MeilisearchAdapter::new(meili_url, api_key);
        adapter.configure_index().await;
        Arc::new(adapter)
    } else {
        Arc::new(TantivySearchAdapter::new("./data/search_index"))
    };
    let search_service = Arc::new(SearchService::new(
        search_engine_impl,
        repos.projects.clone(),
        repos.notes.clone(),
        repos.tickets.clone(),
    ));
    let _ = search_service.reindex_all().await;

    let search_engine = search_service.engine_name();
    let storage: Arc<dyn BlobStorage> = Arc::new(LocalFsStorage::new("./data/attachments"));
    let storage_backend = if std::env::var("RUSTFS_ENDPOINT").is_ok() {
        "rustfs (s3)"
    } else {
        storage.backend_name()
    };
    let ai_provider_impl: Arc<dyn AiProvider> = if let Ok(key) = std::env::var("OPENAI_API_KEY") {
        let model = std::env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".into());
        Arc::new(OpenAiAdapter::new(key, model))
    } else if let Ok(key) = std::env::var("ANTHROPIC_API_KEY") {
        let model = std::env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-3-5-sonnet-latest".into());
        Arc::new(AnthropicAdapter::new(key, model))
    } else {
        let url = std::env::var("OLLAMA_URL").unwrap_or_else(|_| "http://ollama:11434".into());
        let model = std::env::var("OLLAMA_MODEL").unwrap_or_else(|_| "llama3.2".into());
        Arc::new(OllamaAiAdapter::new(url, model))
    };

    let stt_provider_impl: Arc<dyn SpeechToText> = if std::env::var("STT_PROVIDER")
        .map(|s| s.to_lowercase().contains("vosk") || s.to_lowercase().contains("sherpa"))
        .unwrap_or(false)
    {
        let url = std::env::var("VOSK_URL").unwrap_or_else(|_| "http://vosk:2700".into());
        Arc::new(SherpaVoskSttAdapter::new(url))
    } else {
        let url = std::env::var("WHISPER_URL").unwrap_or_else(|_| "http://whisper:8000".into());
        let model = std::env::var("WHISPER_MODEL").unwrap_or_else(|_| "Systran/faster-whisper-small".into());
        Arc::new(WhisperSttAdapter::new(url, model))
    };

    let ai_service = Arc::new(AiAssistantService::new(ai_provider_impl, stt_provider_impl));
    let stt_provider = ai_service.stt_provider_name();
    let ai_provider = ai_service.ai_provider_name();

    let auth_mode = std::env::var("AUTH_MODE")
        .unwrap_or_else(|_| "none".to_string())
        .to_lowercase();

    let state = AppState {
        workspace_service: Arc::new(WorkspaceService::new(repos.workspaces)),
        folder_service: Arc::new(FolderService::new(repos.folders)),
        file_service: Arc::new(FileService::new(repos.files)),
        project_service: Arc::new(ProjectService::new(repos.projects.clone())),
        note_service: Arc::new(NoteService::new(repos.notes)),
        ticket_service: Arc::new(TicketService::new(repos.tickets.clone(), repos.projects)),
        gantt_service: Arc::new(GanttService::new(repos.tickets)),
        search_service,
        ai_service,
        storage,
        auth_mode: auth_mode.clone(),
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

    let mut app = Router::new()
        .route("/api/v1/health", get(get_health))
        .route("/api/v1/auth/me", get(get_auth_me))
        .route("/api/v1/workspaces", get(list_workspaces).post(create_workspace))
        .route("/api/v1/folders", get(list_folders).post(create_folder))
        .route("/api/v1/folders/{id}", patch(update_folder).delete(delete_folder))
        .route("/api/v1/files", get(list_files).post(upload_file))
        .route("/api/v1/files/{id}", patch(update_file).delete(delete_file))
        .route("/api/v1/projects", get(list_projects).post(create_project))
        .route("/api/v1/projects/{id}", patch(update_project).delete(delete_project))
        .route("/api/v1/notebooks", get(list_notebooks).post(create_notebook))
        .route("/api/v1/notebooks/{id}", delete(delete_notebook))
        .route("/api/v1/sections", get(list_sections).post(create_section))
        .route("/api/v1/sections/{id}", delete(delete_section))
        .route("/api/v1/pages", get(list_pages).post(create_page))
        .route("/api/v1/pages/{id}", patch(update_page).delete(delete_page))
        .route("/api/v1/pages/{id}/revisions", get(list_page_revisions))
        .route("/api/v1/kanban/columns", get(list_kanban_columns).post(create_kanban_column))
        .route("/api/v1/tickets", get(list_tickets).post(create_ticket))
        .route("/api/v1/tickets/archived", get(list_archived_tickets))
        .route("/api/v1/tickets/{id}", patch(update_ticket).delete(delete_ticket))
        .route("/api/v1/tickets/{id}/restore", axum::routing::post(restore_ticket))
        .route("/api/v1/tickets/{id}/time", get(list_time_entries).post(log_time))
        .route("/api/v1/search", get(search_all))
        .route("/api/v1/search/reindex", axum::routing::post(reindex_search))
        .route("/api/v1/gantt", get(get_gantt_schedule))
        .route("/api/v1/gantt/dependencies", axum::routing::post(create_task_dependency))
        .route("/api/v1/gantt/dependencies/{id}", delete(delete_task_dependency))
        .route("/api/v1/ai/generate", axum::routing::post(ai_generate))
        .route("/api/v1/stt/transcribe", axum::routing::post(stt_transcribe))
        .route("/api/v1/attachments", axum::routing::post(upload_attachment))
        .route("/api/v1/attachments/{key}", get(get_attachment))
        .layer(middleware::from_fn_with_state(state.clone(), forward_auth_middleware))
        .with_state(state);

    if let Ok(static_dir) = std::env::var("STATIC_DIR") {
        if std::path::Path::new(&static_dir).exists() {
            let index_file = format!("{}/index.html", static_dir.trim_end_matches('/'));
            tracing::info!("Service du frontend statique depuis {static_dir}");
            app = app.fallback_service(ServeDir::new(&static_dir).fallback(ServeFile::new(index_file)));
        }
    }

    let app = app
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    tracing::info!("Assistant R.T. Webservice écoute sur http://{addr} (AUTH_MODE={auth_mode})");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
