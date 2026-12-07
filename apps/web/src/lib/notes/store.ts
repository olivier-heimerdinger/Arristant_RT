import {
  createTransportClient,
  type CreateNotebookInput,
  type CreatePageInput,
  type CreateSectionInput,
  type Notebook,
  type Page,
  type PageRevision,
  type Section,
  type TransportClient,
  type UpdatePageInput
} from '$lib/transport/client';

const LOCAL_STORAGE_KEY = 'assistant_rt_notes_v1';

interface LocalSnapshot {
  notebooks: Notebook[];
  sections: Section[];
  pages: Page[];
  revisions: PageRevision[];
}

function nowIso(): string {
  return new Date().toISOString();
}

function newId(): string {
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto
    ? crypto.randomUUID()
    : `id-${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

function seedLocalData(): LocalSnapshot {
  const now = nowIso();
  const nbId = newId();
  const secArchId = newId();
  const secRunId = newId();
  const p1Id = newId();
  const p2Id = newId();

  return {
    notebooks: [
      {
        id: nbId,
        project_id: null,
        title: 'Pilotage Technique',
        icon: null,
        color: '#1e87f0',
        position: 0,
        is_documentation: false,
        created_at: now,
        updated_at: now,
        deleted_at: null
      }
    ],
    sections: [
      {
        id: secArchId,
        notebook_id: nbId,
        title: 'Architecture & ADR',
        color: '#32d296',
        position: 0,
        created_at: now,
        updated_at: now,
        deleted_at: null
      },
      {
        id: secRunId,
        notebook_id: nbId,
        title: 'Suivi Équipe & Run',
        color: '#faa05a',
        position: 1,
        created_at: now,
        updated_at: now,
        deleted_at: null
      }
    ],
    pages: [
      {
        id: p1Id,
        section_id: secArchId,
        parent_page_id: null,
        folder_id: null,
        title: 'Bienvenue dans vos Notes (OneNote)',
        slug: 'bienvenue-notes',
        content_md: [
          '# Poste de Notes — Assistant R.T.',
          '',
          'Organisez vos idées en **Carnets → Sections → Pages & Sous-pages**.',
          '',
          '## Points clés à tester',
          '- [x] Bascule instantanée **WYSIWYG** / **Split** / **Markdown**',
          '- [x] Sauvegarde automatique et **Historique des révisions**',
          '- [ ] Créer une sous-page technique ou un nouveau carnet',
          '',
          '> Astuce : En mode Split, modifiez le Markdown à gauche pour voir le rendu enrichi en direct à droite.'
        ].join('\n'),
        kind: 'note',
        position: 0,
        is_pinned: true,
        created_at: now,
        updated_at: now,
        deleted_at: null
      },
      {
        id: p2Id,
        section_id: secArchId,
        parent_page_id: p1Id,
        folder_id: null,
        title: 'Sous-page : Checklist Podman',
        slug: 'checklist-podman',
        content_md: [
          '## Checklist Infrastructure Podman',
          '',
          '```sh',
          'podman compose -f infra/compose.yml --env-file infra/.env up -d',
          '```',
          '',
          '- [ ] Vérifier PostgreSQL sur `:5432`',
          '- [ ] Vérifier Meilisearch sur `:7700`'
        ].join('\n'),
        kind: 'note',
        position: 1,
        is_pinned: false,
        created_at: now,
        updated_at: now,
        deleted_at: null
      }
    ],
    revisions: []
  };
}

function loadLocal(): LocalSnapshot {
  if (typeof window === 'undefined') return seedLocalData();
  try {
    const raw = localStorage.getItem(LOCAL_STORAGE_KEY);
    if (raw) return JSON.parse(raw) as LocalSnapshot;
  } catch {
    // fallback seed
  }
  const seeded = seedLocalData();
  saveLocal(seeded);
  return seeded;
}

function saveLocal(data: LocalSnapshot): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(LOCAL_STORAGE_KEY, JSON.stringify(data));
  } catch {
    // ignore quota error
  }
}

/**
 * Façade Notes : utilise le backend Rust (Tauri IPC ou Axum REST) dès qu'il est disponible,
 * et bascule proprement en mode persistance locale navigateur (`localStorage`) hors-ligne.
 */
export class NotesRepositoryFacade {
  private client: TransportClient;
  public backendMode: 'rust-backend' | 'browser-local' = 'rust-backend';

  constructor(client: TransportClient = createTransportClient()) {
    this.client = client;
  }

  async listNotebooks(): Promise<Notebook[]> {
    try {
      const items = await this.client.listNotebooks();
      this.backendMode = 'rust-backend';
      return items;
    } catch {
      this.backendMode = 'browser-local';
      return loadLocal().notebooks.filter((n) => !n.deleted_at);
    }
  }

  async createNotebook(input: CreateNotebookInput): Promise<Notebook> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.createNotebook(input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const now = nowIso();
    const nb: Notebook = {
      id: newId(),
      project_id: input.project_id ?? null,
      title: input.title.trim(),
      icon: null,
      color: input.color ?? '#1e87f0',
      position: db.notebooks.length,
      is_documentation: input.is_documentation ?? false,
      created_at: now,
      updated_at: now,
      deleted_at: null
    };
    db.notebooks.push(nb);
    saveLocal(db);
    return nb;
  }

  async listSections(notebookId: string): Promise<Section[]> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.listSections(notebookId);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    return loadLocal().sections.filter((s) => s.notebook_id === notebookId && !s.deleted_at);
  }

  async createSection(input: CreateSectionInput): Promise<Section> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.createSection(input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const now = nowIso();
    const sec: Section = {
      id: newId(),
      notebook_id: input.notebook_id,
      title: input.title.trim(),
      color: input.color ?? '#32d296',
      position: db.sections.length,
      created_at: now,
      updated_at: now,
      deleted_at: null
    };
    db.sections.push(sec);
    saveLocal(db);
    return sec;
  }

  async listPages(sectionId: string): Promise<Page[]> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.listPages(sectionId);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    return loadLocal().pages.filter((p) => p.section_id === sectionId && !p.deleted_at);
  }

  async createPage(input: CreatePageInput): Promise<Page> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.createPage(input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const now = nowIso();
    const page: Page = {
      id: newId(),
      section_id: input.section_id,
      parent_page_id: input.parent_page_id ?? null,
      folder_id: input.folder_id ?? null,
      title: input.title.trim(),
      slug: input.title.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-'),
      content_md: input.content_md ?? '',
      kind: input.kind ?? 'note',
      position: db.pages.length,
      is_pinned: false,
      created_at: now,
      updated_at: now,
      deleted_at: null
    };
    db.pages.push(page);
    saveLocal(db);
    return page;
  }

  async updatePage(id: string, input: UpdatePageInput): Promise<Page> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.updatePage(id, input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const idx = db.pages.findIndex((p) => p.id === id);
    if (idx === -1) throw new Error('Page introuvable');
    const prev = db.pages[idx];

    if (input.save_revision && input.content_md !== undefined && input.content_md !== prev.content_md) {
      db.revisions.unshift({
        id: newId(),
        page_id: prev.id,
        content_md: prev.content_md,
        summary: input.revision_summary ?? 'Point de sauvegarde manuel',
        created_at: nowIso()
      });
    }

    const updated: Page = {
      ...prev,
      title: input.title ?? prev.title,
      content_md: input.content_md ?? prev.content_md,
      section_id: input.section_id ?? prev.section_id,
      folder_id: input.folder_id !== undefined ? input.folder_id : prev.folder_id ?? null,
      is_pinned: input.is_pinned ?? prev.is_pinned,
      updated_at: nowIso()
    };
    db.pages[idx] = updated;
    saveLocal(db);
    return updated;
  }

  async deletePage(id: string): Promise<void> {
    if (this.backendMode === 'rust-backend') {
      try {
        await this.client.deletePage(id);
        return;
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const page = db.pages.find((p) => p.id === id);
    if (page) page.deleted_at = nowIso();
    saveLocal(db);
  }

  async listRevisions(pageId: string): Promise<PageRevision[]> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.listPageRevisions(pageId);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    return loadLocal().revisions.filter((r) => r.page_id === pageId);
  }
}
