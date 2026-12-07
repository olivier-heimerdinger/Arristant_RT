/**
 * Contrats de données partagés entre le Frontend SvelteKit et le Cœur Rust
 * (identiques entre Tauri IPC et l'API REST Axum — ADR-0001).
 */

export interface SystemHealth {
  status: string;
  version: string;
  runtime: string;
  database_engine: string;
  search_engine: string;
  storage_backend: string;
  stt_provider: string;
  ai_provider: string;
}

export interface Project {
  id: string;
  folder_id: string | null;
  key: string;
  name: string;
  description: string | null;
  color: string;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateProjectInput {
  key: string;
  name: string;
  description?: string | null;
  color?: string | null;
  folder_id?: string | null;
}

export interface UpdateProjectInput {
  name?: string;
  description?: string | null;
  color?: string;
  folder_id?: string | null;
}

export interface StoredFile {
  id: string;
  workspace_id: string;
  folder_id: string | null;
  filename: string;
  mime_type: string;
  size_bytes: number;
  storage_key: string;
  created_at: string;
  /** Optionnel : dataUrl local si stocké hors-ligne dans le navigateur */
  local_data_url?: string;
}

export interface UploadFileInput {
  filename: string;
  mime_type?: string;
  data_base64: string;
  folder_id?: string | null;
}

export interface UpdateFileInput {
  filename?: string;
  folder_id?: string | null;
}

export interface Notebook {
  id: string;
  project_id: string | null;
  title: string;
  icon: string | null;
  color: string;
  position: number;
  is_documentation: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface Section {
  id: string;
  notebook_id: string;
  title: string;
  color: string;
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface Folder {
  id: string;
  workspace_id: string;
  parent_folder_id: string | null;
  name: string;
  color: string;
  position: number;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateFolderInput {
  parent_folder_id?: string | null;
  name: string;
  color?: string | null;
}

export interface UpdateFolderInput {
  name?: string;
  color?: string;
  parent_folder_id?: string | null;
}

export interface Page {
  id: string;
  section_id: string;
  parent_page_id: string | null;
  folder_id: string | null;
  title: string;
  slug: string;
  content_md: string;
  kind: 'note' | 'doc';
  position: number;
  is_pinned: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface PageRevision {
  id: string;
  page_id: string;
  content_md: string;
  summary: string | null;
  created_at: string;
}

export interface CreateNotebookInput {
  project_id?: string | null;
  title: string;
  color?: string | null;
  is_documentation?: boolean;
}

export interface CreateSectionInput {
  notebook_id: string;
  title: string;
  color?: string | null;
}

export interface CreatePageInput {
  section_id: string;
  parent_page_id?: string | null;
  folder_id?: string | null;
  title: string;
  content_md?: string;
  kind?: 'note' | 'doc';
}

export interface UpdatePageInput {
  title?: string;
  content_md?: string;
  section_id?: string;
  folder_id?: string | null;
  is_pinned?: boolean;
  save_revision?: boolean;
  revision_summary?: string | null;
}

export type StatusCategory = 'todo' | 'in_progress' | 'done';
export type TicketType = 'feature' | 'bug' | 'support' | 'tech_debt' | 'task' | 'milestone';
export type Priority = 'low' | 'medium' | 'high' | 'critical';
export type TimeCategory = 'dev' | 'support' | 'architecture' | 'meeting' | 'doc';

export interface KanbanColumn {
  id: string;
  project_id: string;
  name: string;
  status_category: StatusCategory;
  wip_limit: number | null;
  position: number;
}

export interface Ticket {
  id: string;
  project_id: string;
  folder_id: string | null;
  code: string;
  title: string;
  description_md: string;
  ticket_type: TicketType;
  priority: Priority;
  column_id: string;
  kanban_position: number;
  source_page_id: string | null;
  start_date: string | null;
  due_date: string | null;
  estimated_minutes: number | null;
  remaining_minutes: number | null;
  progress_percent: number;
  is_milestone: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface TimeEntry {
  id: string;
  ticket_id: string;
  category: TimeCategory;
  duration_minutes: number;
  note: string | null;
  logged_at: string;
}

export interface CreateColumnInput {
  project_id: string;
  name: string;
  status_category?: StatusCategory;
  wip_limit?: number | null;
}

export interface CreateTicketInput {
  project_id: string;
  folder_id?: string | null;
  title: string;
  description_md?: string;
  ticket_type?: TicketType;
  priority?: Priority;
  column_id?: string | null;
  source_page_id?: string | null;
  start_date?: string | null;
  due_date?: string | null;
  estimated_minutes?: number | null;
  remaining_minutes?: number | null;
  is_milestone?: boolean;
}

export interface UpdateTicketInput {
  title?: string;
  description_md?: string;
  ticket_type?: TicketType;
  priority?: Priority;
  column_id?: string;
  kanban_position?: number;
  folder_id?: string | null;
  start_date?: string | null;
  due_date?: string | null;
  estimated_minutes?: number | null;
  remaining_minutes?: number | null;
  progress_percent?: number;
  is_milestone?: boolean;
}

export interface LogTimeInput {
  ticket_id: string;
  category: TimeCategory;
  duration_minutes: number;
  note?: string | null;
}

export type SearchEntityType = 'note' | 'doc' | 'ticket';

export interface SearchHit {
  id: string;
  entity_type: SearchEntityType;
  title: string;
  snippet: string;
  score: number;
}

export type DependencyType = 'FS' | 'SS' | 'FF' | 'SF';

export interface TaskDependency {
  id: string;
  predecessor_id: string;
  successor_id: string;
  dependency_type: DependencyType;
  lag_minutes: number;
}

export interface ScheduleConflict {
  predecessor_id: string;
  successor_id: string;
  message: string;
}

export interface GanttSchedule {
  tasks: Ticket[];
  dependencies: TaskDependency[];
  critical_task_ids: string[];
  conflicts: ScheduleConflict[];
}

export interface CreateDependencyInput {
  project_id: string;
  predecessor_id: string;
  successor_id: string;
  dependency_type?: DependencyType;
  lag_minutes?: number;
}

export type AiGenerationMode = 'ticket' | 'doc' | 'summary';

export interface AiGeneratedDraft {
  mode: AiGenerationMode;
  suggested_title: string;
  content_md: string;
  provider: string;
  model: string;
}

export interface TranscriptionResult {
  text: string;
  language: string;
  provider: string;
  duration_ms: number;
}

export interface AuthUser {
  authenticated: boolean;
  auth_mode: string;
  username: string;
  display_name: string | null;
  email: string | null;
  groups: string[];
  is_admin?: boolean;
}

export interface Workspace {
  id: string;
  slug: string;
  name: string;
  owner_username: string;
  is_guest: boolean;
  created_at: string;
  updated_at: string;
}

export interface CreateWorkspaceInput {
  name: string;
  is_guest?: boolean;
}

const ACTIVE_WORKSPACE_KEY = 'assistant_rt_workspace_id';

export function getActiveWorkspaceId(): string | null {
  if (typeof window === 'undefined') return null;
  try {
    return localStorage.getItem(ACTIVE_WORKSPACE_KEY);
  } catch {
    return null;
  }
}

export function setActiveWorkspaceId(id: string): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(ACTIVE_WORKSPACE_KEY, id);
  } catch {
    // ignore
  }
}

export interface TransportClient {
  readonly mode: 'tauri-ipc' | 'http-rest';
  getHealth(): Promise<SystemHealth>;
  getAuthMe(): Promise<AuthUser>;
  listWorkspaces(): Promise<Workspace[]>;
  createWorkspace(input: CreateWorkspaceInput): Promise<Workspace>;
  listProjects(): Promise<Project[]>;
  createProject(input: CreateProjectInput): Promise<Project>;
  updateProject(id: string, input: UpdateProjectInput): Promise<Project>;
  deleteProject(id: string): Promise<void>;

  listFiles(): Promise<StoredFile[]>;
  uploadFile(input: UploadFileInput): Promise<StoredFile>;
  updateFile(id: string, input: UpdateFileInput): Promise<StoredFile>;
  deleteFile(id: string): Promise<void>;

  listNotebooks(): Promise<Notebook[]>;
  createNotebook(input: CreateNotebookInput): Promise<Notebook>;
  deleteNotebook(id: string): Promise<void>;

  listSections(notebookId: string): Promise<Section[]>;
  createSection(input: CreateSectionInput): Promise<Section>;
  deleteSection(id: string): Promise<void>;

  listPages(sectionId: string): Promise<Page[]>;
  createPage(input: CreatePageInput): Promise<Page>;
  updatePage(id: string, input: UpdatePageInput): Promise<Page>;
  deletePage(id: string): Promise<void>;
  listPageRevisions(pageId: string): Promise<PageRevision[]>;

  listFolders(): Promise<Folder[]>;
  createFolder(input: CreateFolderInput): Promise<Folder>;
  updateFolder(id: string, input: UpdateFolderInput): Promise<Folder>;
  deleteFolder(id: string): Promise<void>;

  listKanbanColumns(projectId: string): Promise<KanbanColumn[]>;
  createKanbanColumn(input: CreateColumnInput): Promise<KanbanColumn>;
  listTickets(projectId: string): Promise<Ticket[]>;
  listArchivedTickets(projectId: string): Promise<Ticket[]>;
  createTicket(input: CreateTicketInput): Promise<Ticket>;
  updateTicket(id: string, input: UpdateTicketInput): Promise<Ticket>;
  deleteTicket(id: string): Promise<void>;
  restoreTicket(id: string): Promise<void>;
  listTimeEntries(ticketId: string): Promise<TimeEntry[]>;
  logTime(input: LogTimeInput): Promise<TimeEntry>;

  searchAll(query: string, entityType?: SearchEntityType | null): Promise<SearchHit[]>;
  reindexSearch(): Promise<{ indexed: number; engine: string }>;

  getGanttSchedule(projectId: string): Promise<GanttSchedule>;
  createTaskDependency(input: CreateDependencyInput): Promise<TaskDependency>;
  deleteTaskDependency(id: string): Promise<void>;

  aiGenerate(mode: AiGenerationMode, rawText: string): Promise<AiGeneratedDraft>;
  sttTranscribe(audioBase64: string, language?: string): Promise<TranscriptionResult>;
}

type TauriInvoke = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

interface TauriWindow extends Window {
  __TAURI_INTERNALS__?: {
    invoke: TauriInvoke;
  };
}

export function isTauriEnvironment(): boolean {
  return typeof window !== 'undefined' && Boolean((window as TauriWindow).__TAURI_INTERNALS__);
}

export class HttpTransportClient implements TransportClient {
  readonly mode = 'http-rest' as const;

  constructor(
    private readonly baseUrl: string = 'http://localhost:8080/api/v1',
    private readonly fetchImpl: typeof fetch = fetch
  ) {}

  private buildInit(init?: RequestInit): RequestInit | undefined {
    const wsId = getActiveWorkspaceId();
    if (!wsId) return init;
    const headers = new Headers(init?.headers);
    headers.set('X-Workspace-Id', wsId);
    return { ...init, headers };
  }

  private async requestJson<T>(path: string, init?: RequestInit): Promise<T> {
    const url = `${this.baseUrl}${path}`;
    const finalInit = this.buildInit(init);
    const res = finalInit ? await this.fetchImpl(url, finalInit) : await this.fetchImpl(url);
    if (!res.ok) {
      const payload = (await res.json().catch(() => ({}))) as { error?: string };
      throw new Error(payload.error ?? `HTTP ${res.status} sur ${path}`);
    }
    return (await res.json()) as T;
  }

  private async requestVoid(path: string, init?: RequestInit): Promise<void> {
    const finalInit = this.buildInit(init);
    const res = finalInit
      ? await this.fetchImpl(`${this.baseUrl}${path}`, finalInit)
      : await this.fetchImpl(`${this.baseUrl}${path}`);
    if (!res.ok) throw new Error(`HTTP ${res.status} sur ${path}`);
  }

  getHealth(): Promise<SystemHealth> {
    return this.requestJson<SystemHealth>('/health');
  }

  getAuthMe(): Promise<AuthUser> {
    return this.requestJson<AuthUser>('/auth/me');
  }

  listWorkspaces(): Promise<Workspace[]> {
    return this.requestJson<Workspace[]>('/workspaces');
  }

  createWorkspace(input: CreateWorkspaceInput): Promise<Workspace> {
    return this.requestJson<Workspace>('/workspaces', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  listProjects(): Promise<Project[]> {
    return this.requestJson<Project[]>('/projects');
  }

  createProject(input: CreateProjectInput): Promise<Project> {
    return this.requestJson<Project>('/projects', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  updateProject(id: string, input: UpdateProjectInput): Promise<Project> {
    return this.requestJson<Project>(`/projects/${encodeURIComponent(id)}`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deleteProject(id: string): Promise<void> {
    return this.requestVoid(`/projects/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  listFiles(): Promise<StoredFile[]> {
    return this.requestJson<StoredFile[]>('/files');
  }

  uploadFile(input: UploadFileInput): Promise<StoredFile> {
    return this.requestJson<StoredFile>('/files', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  updateFile(id: string, input: UpdateFileInput): Promise<StoredFile> {
    return this.requestJson<StoredFile>(`/files/${encodeURIComponent(id)}`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deleteFile(id: string): Promise<void> {
    return this.requestVoid(`/files/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  listNotebooks(): Promise<Notebook[]> {
    return this.requestJson<Notebook[]>('/notebooks');
  }

  createNotebook(input: CreateNotebookInput): Promise<Notebook> {
    return this.requestJson<Notebook>('/notebooks', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deleteNotebook(id: string): Promise<void> {
    return this.requestVoid(`/notebooks/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  listSections(notebookId: string): Promise<Section[]> {
    return this.requestJson<Section[]>(`/sections?notebook_id=${encodeURIComponent(notebookId)}`);
  }

  createSection(input: CreateSectionInput): Promise<Section> {
    return this.requestJson<Section>('/sections', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deleteSection(id: string): Promise<void> {
    return this.requestVoid(`/sections/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  listPages(sectionId: string): Promise<Page[]> {
    return this.requestJson<Page[]>(`/pages?section_id=${encodeURIComponent(sectionId)}`);
  }

  createPage(input: CreatePageInput): Promise<Page> {
    return this.requestJson<Page>('/pages', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  updatePage(id: string, input: UpdatePageInput): Promise<Page> {
    return this.requestJson<Page>(`/pages/${encodeURIComponent(id)}`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deletePage(id: string): Promise<void> {
    return this.requestVoid(`/pages/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  listPageRevisions(pageId: string): Promise<PageRevision[]> {
    return this.requestJson<PageRevision[]>(`/pages/${encodeURIComponent(pageId)}/revisions`);
  }

  listFolders(): Promise<Folder[]> {
    return this.requestJson<Folder[]>('/folders');
  }

  createFolder(input: CreateFolderInput): Promise<Folder> {
    return this.requestJson<Folder>('/folders', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  updateFolder(id: string, input: UpdateFolderInput): Promise<Folder> {
    return this.requestJson<Folder>(`/folders/${encodeURIComponent(id)}`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deleteFolder(id: string): Promise<void> {
    return this.requestVoid(`/folders/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  listKanbanColumns(projectId: string): Promise<KanbanColumn[]> {
    return this.requestJson<KanbanColumn[]>(
      `/kanban/columns?project_id=${encodeURIComponent(projectId)}`
    );
  }

  createKanbanColumn(input: CreateColumnInput): Promise<KanbanColumn> {
    return this.requestJson<KanbanColumn>('/kanban/columns', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  listTickets(projectId: string): Promise<Ticket[]> {
    return this.requestJson<Ticket[]>(`/tickets?project_id=${encodeURIComponent(projectId)}`);
  }

  listArchivedTickets(projectId: string): Promise<Ticket[]> {
    return this.requestJson<Ticket[]>(
      `/tickets/archived?project_id=${encodeURIComponent(projectId)}`
    );
  }

  createTicket(input: CreateTicketInput): Promise<Ticket> {
    return this.requestJson<Ticket>('/tickets', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  updateTicket(id: string, input: UpdateTicketInput): Promise<Ticket> {
    return this.requestJson<Ticket>(`/tickets/${encodeURIComponent(id)}`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deleteTicket(id: string): Promise<void> {
    return this.requestVoid(`/tickets/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  restoreTicket(id: string): Promise<void> {
    return this.requestVoid(`/tickets/${encodeURIComponent(id)}/restore`, { method: 'POST' });
  }

  listTimeEntries(ticketId: string): Promise<TimeEntry[]> {
    return this.requestJson<TimeEntry[]>(`/tickets/${encodeURIComponent(ticketId)}/time`);
  }

  logTime(input: LogTimeInput): Promise<TimeEntry> {
    return this.requestJson<TimeEntry>(`/tickets/${encodeURIComponent(input.ticket_id)}/time`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  searchAll(query: string, entityType?: SearchEntityType | null): Promise<SearchHit[]> {
    const params = new URLSearchParams({ q: query });
    if (entityType) params.set('entity_type', entityType);
    return this.requestJson<SearchHit[]>(`/search?${params.toString()}`);
  }

  reindexSearch(): Promise<{ indexed: number; engine: string }> {
    return this.requestJson<{ indexed: number; engine: string }>('/search/reindex', {
      method: 'POST'
    });
  }

  getGanttSchedule(projectId: string): Promise<GanttSchedule> {
    return this.requestJson<GanttSchedule>(`/gantt?project_id=${encodeURIComponent(projectId)}`);
  }

  createTaskDependency(input: CreateDependencyInput): Promise<TaskDependency> {
    return this.requestJson<TaskDependency>('/gantt/dependencies', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
  }

  deleteTaskDependency(id: string): Promise<void> {
    return this.requestVoid(`/gantt/dependencies/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  aiGenerate(mode: AiGenerationMode, rawText: string): Promise<AiGeneratedDraft> {
    return this.requestJson<AiGeneratedDraft>('/ai/generate', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ mode, raw_text: rawText })
    });
  }

  sttTranscribe(audioBase64: string, language = 'fr'): Promise<TranscriptionResult> {
    return this.requestJson<TranscriptionResult>('/stt/transcribe', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ audio_base64: audioBase64, language })
    });
  }
}

export class TauriTransportClient implements TransportClient {
  readonly mode = 'tauri-ipc' as const;

  constructor(private readonly invoke: TauriInvoke) {}

  getHealth(): Promise<SystemHealth> {
    return this.invoke<SystemHealth>('get_health');
  }

  async getAuthMe(): Promise<AuthUser> {
    return {
      authenticated: true,
      auth_mode: 'desktop-local',
      username: 'desktop-rt',
      display_name: 'Mode Desktop',
      email: null,
      groups: ['local'],
      is_admin: true
    };
  }

  listWorkspaces(): Promise<Workspace[]> {
    return this.invoke<Workspace[]>('list_workspaces');
  }

  createWorkspace(input: CreateWorkspaceInput): Promise<Workspace> {
    return this.invoke<Workspace>('create_workspace', { input });
  }

  listProjects(): Promise<Project[]> {
    return this.invoke<Project[]>('list_projects');
  }

  createProject(input: CreateProjectInput): Promise<Project> {
    return this.invoke<Project>('create_project', { input });
  }

  updateProject(id: string, input: UpdateProjectInput): Promise<Project> {
    return this.invoke<Project>('update_project', { id, input });
  }

  deleteProject(id: string): Promise<void> {
    return this.invoke<void>('delete_project', { id });
  }

  listFiles(): Promise<StoredFile[]> {
    return this.invoke<StoredFile[]>('list_files');
  }

  uploadFile(input: UploadFileInput): Promise<StoredFile> {
    return this.invoke<StoredFile>('upload_file', { input });
  }

  updateFile(id: string, input: UpdateFileInput): Promise<StoredFile> {
    return this.invoke<StoredFile>('update_file', { id, input });
  }

  deleteFile(id: string): Promise<void> {
    return this.invoke<void>('delete_file', { id });
  }

  listNotebooks(): Promise<Notebook[]> {
    return this.invoke<Notebook[]>('list_notebooks');
  }

  createNotebook(input: CreateNotebookInput): Promise<Notebook> {
    return this.invoke<Notebook>('create_notebook', { input });
  }

  deleteNotebook(id: string): Promise<void> {
    return this.invoke<void>('delete_notebook', { id });
  }

  listSections(notebookId: string): Promise<Section[]> {
    return this.invoke<Section[]>('list_sections', { notebookId });
  }

  createSection(input: CreateSectionInput): Promise<Section> {
    return this.invoke<Section>('create_section', { input });
  }

  deleteSection(id: string): Promise<void> {
    return this.invoke<void>('delete_section', { id });
  }

  listPages(sectionId: string): Promise<Page[]> {
    return this.invoke<Page[]>('list_pages', { sectionId });
  }

  createPage(input: CreatePageInput): Promise<Page> {
    return this.invoke<Page>('create_page', { input });
  }

  updatePage(id: string, input: UpdatePageInput): Promise<Page> {
    return this.invoke<Page>('update_page', { id, input });
  }

  deletePage(id: string): Promise<void> {
    return this.invoke<void>('delete_page', { id });
  }

  listPageRevisions(pageId: string): Promise<PageRevision[]> {
    return this.invoke<PageRevision[]>('list_page_revisions', { pageId });
  }

  listFolders(): Promise<Folder[]> {
    return this.invoke<Folder[]>('list_folders');
  }

  createFolder(input: CreateFolderInput): Promise<Folder> {
    return this.invoke<Folder>('create_folder', { input });
  }

  updateFolder(id: string, input: UpdateFolderInput): Promise<Folder> {
    return this.invoke<Folder>('update_folder', { id, input });
  }

  deleteFolder(id: string): Promise<void> {
    return this.invoke<void>('delete_folder', { id });
  }

  listKanbanColumns(projectId: string): Promise<KanbanColumn[]> {
    return this.invoke<KanbanColumn[]>('list_kanban_columns', { projectId });
  }

  createKanbanColumn(input: CreateColumnInput): Promise<KanbanColumn> {
    return this.invoke<KanbanColumn>('create_kanban_column', { input });
  }

  listTickets(projectId: string): Promise<Ticket[]> {
    return this.invoke<Ticket[]>('list_tickets', { projectId });
  }

  listArchivedTickets(projectId: string): Promise<Ticket[]> {
    return this.invoke<Ticket[]>('list_archived_tickets', { projectId });
  }

  createTicket(input: CreateTicketInput): Promise<Ticket> {
    return this.invoke<Ticket>('create_ticket', { input });
  }

  updateTicket(id: string, input: UpdateTicketInput): Promise<Ticket> {
    return this.invoke<Ticket>('update_ticket', { id, input });
  }

  deleteTicket(id: string): Promise<void> {
    return this.invoke<void>('delete_ticket', { id });
  }

  restoreTicket(id: string): Promise<void> {
    return this.invoke<void>('restore_ticket', { id });
  }

  listTimeEntries(ticketId: string): Promise<TimeEntry[]> {
    return this.invoke<TimeEntry[]>('list_time_entries', { ticketId });
  }

  logTime(input: LogTimeInput): Promise<TimeEntry> {
    return this.invoke<TimeEntry>('log_time', { input });
  }

  searchAll(query: string, entityType?: SearchEntityType | null): Promise<SearchHit[]> {
    return this.invoke<SearchHit[]>('search_all', {
      query: {
        query,
        entity_types: entityType ? [entityType] : null,
        project_id: null,
        limit: 20
      }
    });
  }

  async reindexSearch(): Promise<{ indexed: number; engine: string }> {
    const indexed = await this.invoke<number>('reindex_search');
    return { indexed, engine: 'tantivy (desktop-embedded)' };
  }

  getGanttSchedule(projectId: string): Promise<GanttSchedule> {
    return this.invoke<GanttSchedule>('get_gantt_schedule', { projectId });
  }

  createTaskDependency(input: CreateDependencyInput): Promise<TaskDependency> {
    return this.invoke<TaskDependency>('create_task_dependency', { input });
  }

  deleteTaskDependency(id: string): Promise<void> {
    return this.invoke<void>('delete_task_dependency', { id });
  }

  aiGenerate(mode: AiGenerationMode, rawText: string): Promise<AiGeneratedDraft> {
    return this.invoke<AiGeneratedDraft>('ai_generate', {
      input: { mode, raw_text: rawText }
    });
  }

  sttTranscribe(audioBase64: string, language = 'fr'): Promise<TranscriptionResult> {
    return this.invoke<TranscriptionResult>('stt_transcribe', {
      audioBase64,
      language
    });
  }
}

export function resolveApiBaseUrl(explicit?: string): string {
  if (explicit) return explicit;
  const envUrl = typeof import.meta !== 'undefined' ? import.meta.env?.VITE_API_URL : undefined;
  if (envUrl) return envUrl;
  if (typeof window !== 'undefined' && window.location.port !== '5173') {
    // En production (derrière Traefik ou servi directement par Axum), même origine : zéro CORS
    return '/api/v1';
  }
  return 'http://localhost:8080/api/v1';
}

export function createTransportClient(apiBaseUrl?: string): TransportClient {
  if (isTauriEnvironment()) {
    const invoke = (window as TauriWindow).__TAURI_INTERNALS__!.invoke;
    return new TauriTransportClient(invoke);
  }
  return new HttpTransportClient(resolveApiBaseUrl(apiBaseUrl));
}
