import {
  createTransportClient,
  type CreateColumnInput,
  type CreateTicketInput,
  type KanbanColumn,
  type LogTimeInput,
  type Project,
  type Ticket,
  type TimeEntry,
  type TransportClient,
  type UpdateProjectInput,
  type UpdateTicketInput
} from '$lib/transport/client';

const LOCAL_KEY = 'assistant_rt_tickets_v1';

interface LocalKanbanDb {
  projects: Project[];
  columns: KanbanColumn[];
  tickets: Ticket[];
  timeEntries: TimeEntry[];
}

function nowIso(): string {
  return new Date().toISOString();
}

function newId(): string {
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto
    ? crypto.randomUUID()
    : `id-${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

function defaultColumns(projectId: string): KanbanColumn[] {
  return [
    { id: newId(), project_id: projectId, name: 'Backlog', status_category: 'todo', wip_limit: null, position: 0 },
    { id: newId(), project_id: projectId, name: 'À faire', status_category: 'todo', wip_limit: 8, position: 1 },
    { id: newId(), project_id: projectId, name: 'En cours', status_category: 'in_progress', wip_limit: 4, position: 2 },
    { id: newId(), project_id: projectId, name: 'Revue', status_category: 'in_progress', wip_limit: 3, position: 3 },
    { id: newId(), project_id: projectId, name: 'Terminé', status_category: 'done', wip_limit: null, position: 4 }
  ];
}

function seedLocal(): LocalKanbanDb {
  const now = nowIso();
  const projectId = newId();
  const cols = defaultColumns(projectId);
  return {
    projects: [
      {
        id: projectId,
        folder_id: null,
        key: 'RT',
        name: 'Assistant R.T.',
        description: 'Projet par défaut (mode local)',
        color: '#1e87f0',
        created_at: now,
        updated_at: now,
        deleted_at: null
      }
    ],
    columns: cols,
    tickets: [
      {
        id: newId(),
        project_id: projectId,
        folder_id: null,
        code: 'RT-1',
        title: 'Configurer le tableau Kanban',
        description_md: '## Objectif\nTester le glisser-déposer et la limite WIP.',
        ticket_type: 'feature',
        priority: 'high',
        column_id: cols[2].id,
        kanban_position: 0,
        source_page_id: null,
        start_date: now,
        due_date: null,
        estimated_minutes: 60,
        remaining_minutes: null,
        progress_percent: 50,
        is_milestone: false,
        created_at: now,
        updated_at: now,
        deleted_at: null
      }
    ],
    timeEntries: []
  };
}

function loadLocal(): LocalKanbanDb {
  if (typeof window === 'undefined') return seedLocal();
  try {
    const raw = localStorage.getItem(LOCAL_KEY);
    if (raw) return JSON.parse(raw) as LocalKanbanDb;
  } catch {
    // ignore
  }
  const seeded = seedLocal();
  saveLocal(seeded);
  return seeded;
}

function saveLocal(db: LocalKanbanDb): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(LOCAL_KEY, JSON.stringify(db));
  } catch {
    // ignore
  }
}

export class TicketsRepositoryFacade {
  private client: TransportClient;
  public backendMode: 'rust-backend' | 'browser-local' = 'rust-backend';

  constructor(client: TransportClient = createTransportClient()) {
    this.client = client;
  }

  async listProjects(): Promise<Project[]> {
    try {
      const items = await this.client.listProjects();
      this.backendMode = 'rust-backend';
      return items;
    } catch {
      this.backendMode = 'browser-local';
      return loadLocal().projects.filter((p) => !p.deleted_at);
    }
  }

  async updateProject(id: string, input: UpdateProjectInput): Promise<Project> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.updateProject(id, input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const idx = db.projects.findIndex((p) => p.id === id);
    if (idx === -1) throw new Error('Projet introuvable');
    const prev = db.projects[idx];
    const updated: Project = {
      ...prev,
      name: input.name !== undefined ? input.name.trim() : prev.name,
      description: input.description !== undefined ? input.description : prev.description,
      color: input.color ?? prev.color,
      folder_id: input.folder_id !== undefined ? input.folder_id : prev.folder_id ?? null,
      remaining_minutes:
        input.remaining_minutes !== undefined
          ? input.remaining_minutes
          : prev.remaining_minutes ?? null,
      updated_at: nowIso()
    };
    db.projects[idx] = updated;
    saveLocal(db);
    return updated;
  }

  async listColumns(projectId: string): Promise<KanbanColumn[]> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.listKanbanColumns(projectId);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    let cols = db.columns.filter((c) => c.project_id === projectId);
    if (cols.length === 0) {
      cols = defaultColumns(projectId);
      db.columns.push(...cols);
      saveLocal(db);
    }
    return cols.sort((a, b) => a.position - b.position);
  }

  async createColumn(input: CreateColumnInput): Promise<KanbanColumn> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.createKanbanColumn(input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const existing = db.columns.filter((c) => c.project_id === input.project_id);
    const col: KanbanColumn = {
      id: newId(),
      project_id: input.project_id,
      name: input.name.trim(),
      status_category: input.status_category ?? 'todo',
      wip_limit: input.wip_limit ?? null,
      position: existing.length
    };
    db.columns.push(col);
    saveLocal(db);
    return col;
  }

  async listTickets(projectId: string): Promise<Ticket[]> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.listTickets(projectId);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    return loadLocal().tickets.filter((t) => t.project_id === projectId && !t.deleted_at);
  }

  async listArchivedTickets(projectId: string): Promise<Ticket[]> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.listArchivedTickets(projectId);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    return loadLocal().tickets.filter((t) => t.project_id === projectId && Boolean(t.deleted_at));
  }

  async restoreTicket(id: string): Promise<void> {
    if (this.backendMode === 'rust-backend') {
      try {
        await this.client.restoreTicket(id);
        return;
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const item = db.tickets.find((t) => t.id === id);
    if (item) {
      item.deleted_at = null;
      item.updated_at = nowIso();
    }
    saveLocal(db);
  }

  async createTicket(input: CreateTicketInput): Promise<Ticket> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.createTicket(input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const proj = db.projects.find((p) => p.id === input.project_id);
    const key = proj?.key ?? 'RT';
    const count = db.tickets.filter((t) => t.project_id === input.project_id).length + 1;
    const cols = await this.listColumns(input.project_id);
    const now = nowIso();
    const ticket: Ticket = {
      id: newId(),
      project_id: input.project_id,
      folder_id: input.folder_id ?? null,
      code: `${key}-${count}`,
      title: input.title.trim(),
      description_md: input.description_md ?? '',
      ticket_type: input.ticket_type ?? 'task',
      priority: input.priority ?? 'medium',
      column_id: input.column_id ?? cols[0].id,
      kanban_position: count,
      source_page_id: input.source_page_id ?? null,
      start_date: input.start_date ?? null,
      due_date: input.due_date ?? null,
      estimated_minutes: input.estimated_minutes ?? null,
      remaining_minutes: input.remaining_minutes ?? null,
      progress_percent: 0,
      is_milestone: input.is_milestone ?? false,
      created_at: now,
      updated_at: now,
      deleted_at: null
    };
    db.tickets.push(ticket);
    saveLocal(db);
    return ticket;
  }

  async updateTicket(id: string, input: UpdateTicketInput): Promise<Ticket> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.updateTicket(id, input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const idx = db.tickets.findIndex((t) => t.id === id);
    if (idx === -1) throw new Error('Ticket introuvable');
    const prev = db.tickets[idx];
    const updated: Ticket = {
      ...prev,
      ...input,
      folder_id: input.folder_id !== undefined ? input.folder_id : prev.folder_id ?? null,
      remaining_minutes:
        input.remaining_minutes !== undefined
          ? input.remaining_minutes
          : prev.remaining_minutes ?? null,
      updated_at: nowIso()
    };
    db.tickets[idx] = updated;
    saveLocal(db);
    return updated;
  }

  async deleteTicket(id: string): Promise<void> {
    if (this.backendMode === 'rust-backend') {
      try {
        await this.client.deleteTicket(id);
        return;
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const item = db.tickets.find((t) => t.id === id);
    if (item) item.deleted_at = nowIso();
    saveLocal(db);
  }

  async listTimeEntries(ticketId: string): Promise<TimeEntry[]> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.listTimeEntries(ticketId);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    return loadLocal().timeEntries.filter((e) => e.ticket_id === ticketId);
  }

  async logTime(input: LogTimeInput): Promise<TimeEntry> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.logTime(input);
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    const db = loadLocal();
    const entry: TimeEntry = {
      id: newId(),
      ticket_id: input.ticket_id,
      category: input.category,
      duration_minutes: input.duration_minutes,
      note: input.note ?? null,
      logged_at: nowIso()
    };
    db.timeEntries.unshift(entry);
    saveLocal(db);
    return entry;
  }
}
