import {
  createTransportClient,
  resolveApiBaseUrl,
  type StoredFile,
  type TransportClient,
  type UpdateFileInput,
  type UploadFileInput
} from '$lib/transport/client';

const LOCAL_STORAGE_KEY = 'assistant_rt_files_v1';
const DEFAULT_WORKSPACE_ID = '00000000-0000-0000-0000-000000000001';

function nowIso(): string {
  return new Date().toISOString();
}

function newId(): string {
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto
    ? crypto.randomUUID()
    : `file-${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

function loadLocal(): StoredFile[] {
  if (typeof window === 'undefined') return [];
  try {
    const raw = localStorage.getItem(LOCAL_STORAGE_KEY);
    if (raw) return JSON.parse(raw) as StoredFile[];
  } catch {
    // ignore
  }
  return [];
}

function saveLocal(items: StoredFile[]): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(LOCAL_STORAGE_KEY, JSON.stringify(items));
  } catch {
    // ignore quota error
  }
}

export function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} o`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} Ko`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} Mo`;
}

export function getFileDownloadUrl(file: StoredFile): string {
  if (file.local_data_url) return file.local_data_url;
  const apiBase = resolveApiBaseUrl();
  const origin = apiBase.replace(/\/api\/v1$/, '');
  return `${origin}/api/v1/attachments/${encodeURIComponent(file.storage_key)}`;
}

/**
 * Lit un objet File navigateur en base64 brut (sans préfixe data:...).
 */
export function readFileAsBase64(file: File): Promise<{ base64: string; dataUrl: string }> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const dataUrl = String(reader.result);
      const base64 = dataUrl.split(',')[1] ?? '';
      resolve({ base64, dataUrl });
    };
    reader.onerror = () => reject(new Error(`Impossible de lire le fichier ${file.name}`));
    reader.readAsDataURL(file);
  });
}

/**
 * Façade Fichiers : utilise le backend Rust (Axum REST / Tauri IPC) et bascule en localStorage hors-ligne.
 */
export class FilesRepositoryFacade {
  private client: TransportClient;
  public backendMode: 'rust-backend' | 'browser-local' = 'rust-backend';

  constructor(client: TransportClient = createTransportClient()) {
    this.client = client;
  }

  async listFiles(): Promise<StoredFile[]> {
    try {
      const items = await this.client.listFiles();
      this.backendMode = 'rust-backend';
      return items;
    } catch {
      this.backendMode = 'browser-local';
      return loadLocal();
    }
  }

  async uploadFile(input: UploadFileInput, localDataUrl?: string): Promise<StoredFile> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.uploadFile(input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }

    const db = loadLocal();
    const estimatedBytes = Math.floor((input.data_base64.length * 3) / 4);
    const safeName = input.filename.replace(/[^a-zA-Z0-9._-]/g, '_');
    const created: StoredFile = {
      id: newId(),
      workspace_id: DEFAULT_WORKSPACE_ID,
      folder_id: input.folder_id ?? null,
      filename: input.filename,
      mime_type: input.mime_type || 'application/octet-stream',
      size_bytes: estimatedBytes,
      storage_key: `${Date.now()}_${safeName}`,
      created_at: nowIso(),
      local_data_url: localDataUrl
    };
    db.unshift(created);
    saveLocal(db);
    return created;
  }

  async updateFile(id: string, input: UpdateFileInput): Promise<StoredFile> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.updateFile(id, input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }

    const db = loadLocal();
    const idx = db.findIndex((f) => f.id === id);
    if (idx === -1) throw new Error('Fichier introuvable.');
    const prev = db[idx];
    const updated: StoredFile = {
      ...prev,
      filename: input.filename !== undefined ? input.filename.trim() : prev.filename,
      folder_id: input.folder_id !== undefined ? input.folder_id : prev.folder_id
    };
    db[idx] = updated;
    saveLocal(db);
    return updated;
  }

  async deleteFile(id: string): Promise<void> {
    if (this.backendMode === 'rust-backend') {
      try {
        await this.client.deleteFile(id);
        return;
      } catch {
        this.backendMode = 'browser-local';
      }
    }

    const db = loadLocal().filter((f) => f.id !== id);
    saveLocal(db);
  }
}
