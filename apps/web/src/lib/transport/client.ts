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

export interface TransportClient {
  readonly mode: 'tauri-ipc' | 'http-rest';
  getHealth(): Promise<SystemHealth>;
  listProjects(): Promise<Project[]>;
  createProject(input: CreateProjectInput): Promise<Project>;
  deleteProject(id: string): Promise<void>;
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

  async getHealth(): Promise<SystemHealth> {
    const res = await this.fetchImpl(`${this.baseUrl}/health`);
    if (!res.ok) throw new Error(`HTTP ${res.status} lors de la lecture de /health`);
    return (await res.json()) as SystemHealth;
  }

  async listProjects(): Promise<Project[]> {
    const res = await this.fetchImpl(`${this.baseUrl}/projects`);
    if (!res.ok) throw new Error(`HTTP ${res.status} lors de la lecture de /projects`);
    return (await res.json()) as Project[];
  }

  async createProject(input: CreateProjectInput): Promise<Project> {
    const res = await this.fetchImpl(`${this.baseUrl}/projects`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
    if (!res.ok) {
      const payload = (await res.json().catch(() => ({}))) as { error?: string };
      throw new Error(payload.error ?? `HTTP ${res.status} lors de la création du projet`);
    }
    return (await res.json()) as Project;
  }

  async deleteProject(id: string): Promise<void> {
    const res = await this.fetchImpl(`${this.baseUrl}/projects/${encodeURIComponent(id)}`, {
      method: 'DELETE'
    });
    if (!res.ok) throw new Error(`HTTP ${res.status} lors de la suppression du projet`);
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
}

/**
 * Fabrique automatiquement le client adapté au runtime courant (Desktop Tauri ou Webservice).
 */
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
