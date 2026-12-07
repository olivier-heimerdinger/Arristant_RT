import {
  createTransportClient,
  type CreateFolderInput,
  type Folder,
  type TransportClient,
  type UpdateFolderInput
} from '$lib/transport/client';

const LOCAL_STORAGE_KEY = 'assistant_rt_folders_v1';
const DEFAULT_WORKSPACE_ID = '00000000-0000-0000-0000-000000000001';

export interface FolderTreeNode {
  folder: Folder;
  depth: number;
  pathLabel: string;
}

function nowIso(): string {
  return new Date().toISOString();
}

function newId(): string {
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto
    ? crypto.randomUUID()
    : `fld-${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

function loadLocal(): Folder[] {
  if (typeof window === 'undefined') return [];
  try {
    const raw = localStorage.getItem(LOCAL_STORAGE_KEY);
    if (raw) return JSON.parse(raw) as Folder[];
  } catch {
    // ignore storage errors
  }
  return [];
}

function saveLocal(items: Folder[]): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(LOCAL_STORAGE_KEY, JSON.stringify(items));
  } catch {
    // ignore quota errors
  }
}

/**
 * Vérifie si déplacer `folderId` sous `newParentId` créerait un cycle.
 */
export function wouldCreateFolderCycle(
  folders: Folder[],
  folderId: string,
  newParentId: string | null
): boolean {
  if (!newParentId) return false;
  if (newParentId === folderId) return true;

  const parentMap = new Map<string, string | null>();
  for (const f of folders) {
    parentMap.set(f.id, f.parent_folder_id);
  }

  const visited = new Set<string>();
  let cursor: string | null = newParentId;
  while (cursor && !visited.has(cursor)) {
    visited.add(cursor);
    const parent = parentMap.get(cursor) ?? null;
    if (parent === folderId) return true;
    cursor = parent;
  }
  return false;
}

/**
 * Aplatit une liste de dossiers en ordre hiérarchique avec profondeur et chemin complet.
 */
export function flattenFolderTree(folders: Folder[]): FolderTreeNode[] {
  const active = folders.filter((f) => !f.deleted_at);
  const byParent = new Map<string | null, Folder[]>();
  const knownIds = new Set(active.map((f) => f.id));

  for (const folder of active) {
    const parentKey =
      folder.parent_folder_id && knownIds.has(folder.parent_folder_id)
        ? folder.parent_folder_id
        : null;
    const list = byParent.get(parentKey) ?? [];
    list.push(folder);
    byParent.set(parentKey, list);
  }

  for (const list of byParent.values()) {
    list.sort((a, b) => a.position - b.position || a.name.localeCompare(b.name, 'fr'));
  }

  const result: FolderTreeNode[] = [];
  const visited = new Set<string>();

  function walk(parentId: string | null, depth: number, prefix: string) {
    const children = byParent.get(parentId) ?? [];
    for (const child of children) {
      if (visited.has(child.id)) continue;
      visited.add(child.id);
      const pathLabel = prefix ? `${prefix} / ${child.name}` : child.name;
      result.push({ folder: child, depth, pathLabel });
      walk(child.id, depth + 1, pathLabel);
    }
  }

  walk(null, 0, '');
  return result;
}

/**
 * Façade Dossiers : utilise le backend Rust (Tauri IPC ou Axum REST) dès qu'il est disponible,
 * et bascule proprement en mode persistance locale navigateur (`localStorage`) hors-ligne.
 */
export class FoldersRepositoryFacade {
  private client: TransportClient;
  public backendMode: 'rust-backend' | 'browser-local' = 'rust-backend';

  constructor(client: TransportClient = createTransportClient()) {
    this.client = client;
  }

  async listFolders(): Promise<Folder[]> {
    try {
      const items = await this.client.listFolders();
      this.backendMode = 'rust-backend';
      return items;
    } catch {
      this.backendMode = 'browser-local';
      return loadLocal().filter((f) => !f.deleted_at);
    }
  }

  async createFolder(input: CreateFolderInput): Promise<Folder> {
    const trimmed = input.name.trim();
    if (!trimmed) throw new Error('Le nom du dossier ne peut pas être vide.');

    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.createFolder({ ...input, name: trimmed });
      } catch {
        this.backendMode = 'browser-local';
      }
    }

    const db = loadLocal();
    const now = nowIso();
    const folder: Folder = {
      id: newId(),
      workspace_id: DEFAULT_WORKSPACE_ID,
      parent_folder_id: input.parent_folder_id ?? null,
      name: trimmed,
      color: input.color ?? '#805ad5',
      position: db.length,
      created_at: now,
      updated_at: now,
      deleted_at: null
    };
    db.push(folder);
    saveLocal(db);
    return folder;
  }

  async updateFolder(id: string, input: UpdateFolderInput): Promise<Folder> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.updateFolder(id, input);
      } catch (err) {
        if (err instanceof Error && err.message.includes('Impossible de déplacer')) {
          throw err;
        }
        this.backendMode = 'browser-local';
      }
    }

    const db = loadLocal();
    const idx = db.findIndex((f) => f.id === id && !f.deleted_at);
    if (idx === -1) throw new Error('Dossier introuvable.');

    const prev = db[idx];
    const nextParent =
      input.parent_folder_id !== undefined ? input.parent_folder_id : prev.parent_folder_id;

    if (
      input.parent_folder_id !== undefined &&
      wouldCreateFolderCycle(
        db.filter((f) => !f.deleted_at),
        id,
        nextParent
      )
    ) {
      throw new Error(
        "Impossible de déplacer un dossier dans lui-même ou l'un de ses sous-dossiers."
      );
    }

    const nextName = input.name !== undefined ? input.name.trim() : prev.name;
    if (!nextName) throw new Error('Le nom du dossier ne peut pas être vide.');

    const updated: Folder = {
      ...prev,
      name: nextName,
      color: input.color ?? prev.color,
      parent_folder_id: nextParent,
      updated_at: nowIso()
    };
    db[idx] = updated;
    saveLocal(db);
    return updated;
  }

  async deleteFolder(id: string): Promise<void> {
    if (this.backendMode === 'rust-backend') {
      try {
        await this.client.deleteFolder(id);
        return;
      } catch {
        this.backendMode = 'browser-local';
      }
    }

    const db = loadLocal();
    const now = nowIso();
    for (const f of db) {
      if (f.id === id) {
        f.deleted_at = now;
      } else if (f.parent_folder_id === id) {
        f.parent_folder_id = null;
        f.updated_at = now;
      }
    }
    saveLocal(db);
  }
}
