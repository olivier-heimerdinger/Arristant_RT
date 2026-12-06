use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use core_application::health::SystemHealth;
use core_application::projects::{CreateProjectInput, ProjectService};
use core_domain::error::DomainError;
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    project_service: Arc<ProjectService>,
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

    let project_repo = infra_db::connect_project_repository(&database_url).await?;
    let db_engine = project_repo.engine_name();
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
        project_service: Arc::new(ProjectService::new(project_repo)),
        health: SystemHealth::ok(
            "webservice (axum)",
            db_engine,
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
