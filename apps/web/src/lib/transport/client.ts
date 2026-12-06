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

export interface Page {
  id: string;
  section_id: string;
  parent_page_id: string | null;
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
  title: string;
  content_md?: string;
  kind?: 'note' | 'doc';
}

export interface UpdatePageInput {
  title?: string;
  content_md?: string;
  is_pinned?: boolean;
  save_revision?: boolean;
  revision_summary?: string | null;
}

export interface TransportClient {
  readonly mode: 'tauri-ipc' | 'http-rest';
  getHealth(): Promise<SystemHealth>;
  listProjects(): Promise<Project[]>;
  createProject(input: CreateProjectInput): Promise<Project>;
  deleteProject(id: string): Promise<void>;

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

  private async requestJson<T>(path: string, init?: RequestInit): Promise<T> {
    const url = `${this.baseUrl}${path}`;
    const res = init ? await this.fetchImpl(url, init) : await this.fetchImpl(url);
    if (!res.ok) {
      const payload = (await res.json().catch(() => ({}))) as { error?: string };
      throw new Error(payload.error ?? `HTTP ${res.status} sur ${path}`);
    }
    return (await res.json()) as T;
  }

  private async requestVoid(path: string, init?: RequestInit): Promise<void> {
    const res = await this.fetchImpl(`${this.baseUrl}${path}`, init);
    if (!res.ok) throw new Error(`HTTP ${res.status} sur ${path}`);
  }

  getHealth(): Promise<SystemHealth> {
    return this.requestJson<SystemHealth>('/health');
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

  deleteProject(id: string): Promise<void> {
    return this.requestVoid(`/projects/${encodeURIComponent(id)}`, { method: 'DELETE' });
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
}

export class TauriTransportClient implements TransportClient {
  readonly mode = 'tauri-ipc' as const;

  constructor(private readonly invoke: TauriInvoke) {}

  getHealth(): Promise<SystemHealth> {
    return this.invoke<SystemHealth>('get_health');
  }

  listProjects(): Promise<Project[]> {
    return this.invoke<Project[]>('list_projects');
  }

  createProject(input: CreateProjectInput): Promise<Project> {
    return this.invoke<Project>('create_project', { input });
  }

  deleteProject(id: string): Promise<void> {
    return this.invoke<void>('delete_project', { id });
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
}

export function createTransportClient(apiBaseUrl?: string): TransportClient {
  if (isTauriEnvironment()) {
    const invoke = (window as TauriWindow).__TAURI_INTERNALS__!.invoke;
    return new TauriTransportClient(invoke);
  }
  const resolvedUrl =
    apiBaseUrl ??
    (typeof import.meta !== 'undefined' && import.meta.env?.VITE_API_URL) ??
    'http://localhost:8080/api/v1';
  return new HttpTransportClient(resolvedUrl);
}
