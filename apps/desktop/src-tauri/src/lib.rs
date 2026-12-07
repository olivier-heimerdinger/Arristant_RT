use std::sync::Arc;

use base64::Engine as _;
use core_application::ai::{AiAssistantService, AiGenerateInput, AiGeneratedDraft};
use core_application::files::{FileService, UpdateFileInput};
use core_application::folders::{CreateFolderInput, FolderService, UpdateFolderInput};
use core_application::gantt::{CreateDependencyInput, GanttSchedule, GanttService};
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
use core_domain::entities::file::StoredFile;
use core_domain::entities::folder::Folder;
use core_domain::entities::note::{Notebook, Page, PageRevision, Section};
use core_domain::entities::project::Project;
use core_domain::entities::ticket::{KanbanColumn, TaskDependency, Ticket, TimeEntry};
use core_domain::entities::workspace::{Workspace, DEFAULT_WORKSPACE_ID};
use core_domain::ports::search::{SearchHit, SearchQuery};
use core_domain::ports::storage::BlobStorage;
use core_domain::ports::stt::TranscriptionResult;
use infra_ai::OllamaAiAdapter;
use infra_search::TantivySearchAdapter;
use infra_storage::LocalFsStorage;
use infra_stt::WhisperSttAdapter;
use tauri::State;
use uuid::Uuid;

struct DesktopState {
    workspace_service: Arc<WorkspaceService>,
    folder_service: Arc<FolderService>,
    file_service: Arc<FileService>,
    storage: Arc<dyn BlobStorage>,
    project_service: Arc<ProjectService>,
    note_service: Arc<NoteService>,
    ticket_service: Arc<TicketService>,
    gantt_service: Arc<GanttService>,
    search_service: Arc<SearchService>,
    ai_service: Arc<AiAssistantService>,
    health: SystemHealth,
}

#[tauri::command]
fn get_health(state: State<'_, DesktopState>) -> SystemHealth {
    state.health.clone()
}

#[tauri::command]
async fn list_workspaces(state: State<'_, DesktopState>) -> Result<Vec<Workspace>, String> {
    state
        .workspace_service
        .ensure_and_list_for_user("local-rt", Some("Mode Desktop"), true)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_workspace(
    state: State<'_, DesktopState>,
    input: CreateWorkspaceInput,
) -> Result<Workspace, String> {
    state
        .workspace_service
        .create_workspace("local-rt", input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_folders(state: State<'_, DesktopState>) -> Result<Vec<Folder>, String> {
    state
        .folder_service
        .list_folders(DEFAULT_WORKSPACE_ID)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_folder(
    state: State<'_, DesktopState>,
    input: CreateFolderInput,
) -> Result<Folder, String> {
    state
        .folder_service
        .create_folder(DEFAULT_WORKSPACE_ID, input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_folder(
    state: State<'_, DesktopState>,
    id: Uuid,
    input: UpdateFolderInput,
) -> Result<Folder, String> {
    state
        .folder_service
        .update_folder(id, input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_folder(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.folder_service.delete_folder(id).await.map_err(|e| e.to_string())
}

#[derive(serde::Deserialize)]
struct DesktopUploadFileInput {
    filename: String,
    mime_type: Option<String>,
    data_base64: String,
    folder_id: Option<Uuid>,
}

#[tauri::command]
async fn list_files(state: State<'_, DesktopState>) -> Result<Vec<StoredFile>, String> {
    state
        .file_service
        .list_files(DEFAULT_WORKSPACE_ID)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn upload_file(
    state: State<'_, DesktopState>,
    input: DesktopUploadFileInput,
) -> Result<StoredFile, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.data_base64.trim())
        .map_err(|e| format!("Fichier base64 invalide : {e}"))?;
    let safe_name: String = input
        .filename
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let key = format!("{}_{}", Uuid::now_v7(), safe_name);
    let mime = input
        .mime_type
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| "application/octet-stream".to_string());
    state.storage.put(&key, &bytes, &mime).await.map_err(|e| e.to_string())?;
    state
        .file_service
        .register_file(
            DEFAULT_WORKSPACE_ID,
            input.folder_id,
            input.filename,
            mime,
            bytes.len() as i64,
            key,
        )
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_file(
    state: State<'_, DesktopState>,
    id: Uuid,
    input: UpdateFileInput,
) -> Result<StoredFile, String> {
    state.file_service.update_file(id, input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_file(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    if let Ok(Some(existing)) = state.file_service.find_file(id).await {
        let _ = state.storage.delete(&existing.storage_key).await;
    }
    state.file_service.delete_file(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_project(
    state: State<'_, DesktopState>,
    id: Uuid,
    input: UpdateProjectInput,
) -> Result<Project, String> {
    state.project_service.update_project(id, input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_projects(state: State<'_, DesktopState>) -> Result<Vec<Project>, String> {
    state.project_service.list_projects().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_project(
    state: State<'_, DesktopState>,
    input: CreateProjectInput,
) -> Result<Project, String> {
    state.project_service.create_project(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_project(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.project_service.delete_project(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_notebooks(state: State<'_, DesktopState>) -> Result<Vec<Notebook>, String> {
    state.note_service.list_notebooks().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_notebook(
    state: State<'_, DesktopState>,
    input: CreateNotebookInput,
) -> Result<Notebook, String> {
    state.note_service.create_notebook(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_notebook(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.note_service.delete_notebook(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_sections(
    state: State<'_, DesktopState>,
    notebook_id: Uuid,
) -> Result<Vec<Section>, String> {
    state.note_service.list_sections(notebook_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_section(
    state: State<'_, DesktopState>,
    input: CreateSectionInput,
) -> Result<Section, String> {
    state.note_service.create_section(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_section(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.note_service.delete_section(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_pages(state: State<'_, DesktopState>, section_id: Uuid) -> Result<Vec<Page>, String> {
    state.note_service.list_pages(section_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_page(
    state: State<'_, DesktopState>,
    input: CreatePageInput,
) -> Result<Page, String> {
    state.note_service.create_page(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_page(
    state: State<'_, DesktopState>,
    id: Uuid,
    input: UpdatePageInput,
) -> Result<Page, String> {
    state.note_service.update_page(id, input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_page(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.note_service.delete_page(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_page_revisions(
    state: State<'_, DesktopState>,
    page_id: Uuid,
) -> Result<Vec<PageRevision>, String> {
    state.note_service.list_revisions(page_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_kanban_columns(
    state: State<'_, DesktopState>,
    project_id: Uuid,
) -> Result<Vec<KanbanColumn>, String> {
    state
        .ticket_service
        .ensure_and_list_columns(project_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_kanban_column(
    state: State<'_, DesktopState>,
    input: CreateColumnInput,
) -> Result<KanbanColumn, String> {
    state.ticket_service.create_column(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_tickets(
    state: State<'_, DesktopState>,
    project_id: Uuid,
) -> Result<Vec<Ticket>, String> {
    state.ticket_service.list_tickets(project_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_archived_tickets(
    state: State<'_, DesktopState>,
    project_id: Uuid,
) -> Result<Vec<Ticket>, String> {
    state
        .ticket_service
        .list_archived_tickets(project_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn restore_ticket(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.ticket_service.restore_ticket(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_ticket(
    state: State<'_, DesktopState>,
    input: CreateTicketInput,
) -> Result<Ticket, String> {
    state.ticket_service.create_ticket(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_ticket(
    state: State<'_, DesktopState>,
    id: Uuid,
    input: UpdateTicketInput,
) -> Result<Ticket, String> {
    state.ticket_service.update_ticket(id, input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_ticket(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.ticket_service.delete_ticket(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_time_entries(
    state: State<'_, DesktopState>,
    ticket_id: Uuid,
) -> Result<Vec<TimeEntry>, String> {
    state.ticket_service.list_time_entries(ticket_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn log_time(
    state: State<'_, DesktopState>,
    input: LogTimeInput,
) -> Result<TimeEntry, String> {
    state.ticket_service.log_time(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_all(
    state: State<'_, DesktopState>,
    query: SearchQuery,
) -> Result<Vec<SearchHit>, String> {
    state.search_service.search(query).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn reindex_search(state: State<'_, DesktopState>) -> Result<usize, String> {
    state.search_service.reindex_all().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_gantt_schedule(
    state: State<'_, DesktopState>,
    project_id: Uuid,
) -> Result<GanttSchedule, String> {
    state.gantt_service.get_schedule(project_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_task_dependency(
    state: State<'_, DesktopState>,
    input: CreateDependencyInput,
) -> Result<TaskDependency, String> {
    state.gantt_service.create_dependency(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_task_dependency(state: State<'_, DesktopState>, id: Uuid) -> Result<(), String> {
    state.gantt_service.delete_dependency(id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ai_generate(
    state: State<'_, DesktopState>,
    input: AiGenerateInput,
) -> Result<AiGeneratedDraft, String> {
    state.ai_service.generate_draft(input).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn launch_program(target: String) -> Result<(), String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err("Cible de programme vide.".into());
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("vbscript:") || lower.starts_with("data:") {
        return Err("Schéma non autorisé.".into());
    }

    #[cfg(target_os = "macos")]
    let status = std::process::Command::new("open").arg(trimmed).spawn();
    #[cfg(target_os = "linux")]
    let status = std::process::Command::new("xdg-open").arg(trimmed).spawn();
    #[cfg(target_os = "windows")]
    let status = std::process::Command::new("cmd")
        .args(["/C", "start", "", trimmed])
        .spawn();

    status
        .map(|_| ())
        .map_err(|e| format!("Impossible de lancer '{trimmed}' : {e}"))
}

#[tauri::command]
async fn stt_transcribe(
    state: State<'_, DesktopState>,
    audio_base64: String,
    language: Option<String>,
) -> Result<TranscriptionResult, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(audio_base64.trim())
        .map_err(|e| format!("Audio base64 invalide : {e}"))?;
    let lang = language.unwrap_or_else(|| "fr".to_string());
    state.ai_service.transcribe(&bytes, &lang).await.map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let rt = tokio::runtime::Runtime::new().expect("Impossible d'initialiser le runtime Tokio");
    let repos = rt
        .block_on(async {
            std::fs::create_dir_all("./data").ok();
            infra_db::connect_repositories("sqlite:./data/assistant_rt_desktop.db").await
        })
        .expect("Impossible de connecter la base SQLite locale");

    let search_service = Arc::new(SearchService::new(
        Arc::new(TantivySearchAdapter::new("./data/search_index")),
        repos.projects.clone(),
        repos.notes.clone(),
        repos.tickets.clone(),
    ));
    let _ = rt.block_on(search_service.reindex_all());

    let ai_service = Arc::new(AiAssistantService::new(
        Arc::new(OllamaAiAdapter::new("http://localhost:11434", "llama3.2")),
        Arc::new(WhisperSttAdapter::new("http://localhost:8001", "Systran/faster-whisper-small")),
    ));

    let state = DesktopState {
        workspace_service: Arc::new(WorkspaceService::new(repos.workspaces)),
        folder_service: Arc::new(FolderService::new(repos.folders)),
        file_service: Arc::new(FileService::new(repos.files)),
        storage: Arc::new(LocalFsStorage::new("./data/attachments")),
        project_service: Arc::new(ProjectService::new(repos.projects.clone())),
        note_service: Arc::new(NoteService::new(repos.notes)),
        ticket_service: Arc::new(TicketService::new(repos.tickets.clone(), repos.projects)),
        gantt_service: Arc::new(GanttService::new(repos.tickets)),
        search_service,
        ai_service,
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
            list_workspaces,
            create_workspace,
            list_folders,
            create_folder,
            update_folder,
            delete_folder,
            list_files,
            upload_file,
            update_file,
            delete_file,
            list_projects,
            create_project,
            update_project,
            delete_project,
            list_notebooks,
            create_notebook,
            delete_notebook,
            list_sections,
            create_section,
            delete_section,
            list_pages,
            create_page,
            update_page,
            delete_page,
            list_page_revisions,
            list_kanban_columns,
            create_kanban_column,
            list_tickets,
            list_archived_tickets,
            create_ticket,
            update_ticket,
            delete_ticket,
            restore_ticket,
            list_time_entries,
            log_time,
            search_all,
            reindex_search,
            get_gantt_schedule,
            create_task_dependency,
            delete_task_dependency,
            ai_generate,
            stt_transcribe,
            launch_program
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors du lancement d'Assistant R.T. Desktop");
}
