use std::sync::Arc;

use core_application::health::SystemHealth;
use core_application::projects::{CreateProjectInput, ProjectService};
use core_domain::entities::project::Project;
use tauri::State;
use uuid::Uuid;

struct DesktopState {
    project_service: Arc<ProjectService>,
    health: SystemHealth,
}

#[tauri::command]
fn get_health(state: State<'_, DesktopState>) -> SystemHealth {
    state.health.clone()
}

#[tauri::command]
async fn list_projects(state: State<'_, DesktopState>) -> Result<Vec<Project>, String> {
    state
        .project_service
        .list_projects()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_project(
    state: State<'_, DesktopState>,
    input: CreateProjectInput,
) -> Result<Project, String> {
    state
        .project_service
        .create_project(input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_project(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state
        .project_service
        .delete_project(id)
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let rt = tokio::runtime::Runtime::new().expect("Impossible d'initialiser le runtime Tokio");
    let project_repo = rt
        .block_on(async {
            std::fs::create_dir_all("./data").ok();
            infra_db::connect_project_repository("sqlite:./data/assistant_rt_desktop.db").await
        })
        .expect("Impossible de connecter la base SQLite locale");

    let state = DesktopState {
        project_service: Arc::new(ProjectService::new(project_repo)),
        health: SystemHealth::ok(
            "desktop (tauri 2)",
            "sqlite",
            "tantivy (desktop-embedded)",
            "local-fs",
            "whisper (self-hosted)",
            "ollama (local)",
        ),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_health,
            list_projects,
            create_project,
            delete_project
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors du lancement d'Assistant R.T. Desktop");
}
