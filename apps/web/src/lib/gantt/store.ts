import { computeClientCriticalPath, detectClientConflicts } from '$lib/gantt/cpm';
import { TicketsRepositoryFacade } from '$lib/tickets/store';
import {
  createTransportClient,
  type CreateDependencyInput,
  type GanttSchedule,
  type TaskDependency,
  type TransportClient
} from '$lib/transport/client';

const DEPS_KEY = 'assistant_rt_gantt_deps_v1';

function loadLocalDeps(): TaskDependency[] {
  if (typeof window === 'undefined') return [];
  try {
    const raw = localStorage.getItem(DEPS_KEY);
    return raw ? (JSON.parse(raw) as TaskDependency[]) : [];
  } catch {
    return [];
  }
}

function saveLocalDeps(deps: TaskDependency[]): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(DEPS_KEY, JSON.stringify(deps));
  } catch {
    // ignore
  }
}

export class GanttRepositoryFacade {
  private client: TransportClient;
  private ticketFacade: TicketsRepositoryFacade;
  public backendMode: 'rust-backend' | 'browser-local' = 'rust-backend';

  constructor(client: TransportClient = createTransportClient()) {
    this.client = client;
    this.ticketFacade = new TicketsRepositoryFacade(client);
  }

  async getSchedule(projectId: string): Promise<GanttSchedule> {
    try {
      const schedule = await this.client.getGanttSchedule(projectId);
      this.backendMode = 'rust-backend';
      return schedule;
    } catch {
      this.backendMode = 'browser-local';
      const tasks = await this.ticketFacade.listTickets(projectId);
      const taskIds = new Set(tasks.map((t) => t.id));
      const deps = loadLocalDeps().filter(
        (d) => taskIds.has(d.predecessor_id) && taskIds.has(d.successor_id)
      );
      return {
        tasks,
        dependencies: deps,
        critical_task_ids: computeClientCriticalPath(tasks, deps),
        conflicts: detectClientConflicts(tasks, deps)
      };
    }
  }

  async createDependency(input: CreateDependencyInput): Promise<TaskDependency> {
    if (this.backendMode === 'rust-backend') {
      try {
        return await this.client.createTaskDependency(input);
      } catch (err) {
        if (err instanceof Error && err.message.includes('boucle')) throw err;
        this.backendMode = 'browser-local';
      }
    }
    if (input.predecessor_id === input.successor_id) {
      throw new Error('Une tâche ne peut pas dépendre d’elle-même.');
    }
    const deps = loadLocalDeps();
    const dep: TaskDependency = {
      id: `dep-${Date.now()}-${Math.random().toString(16).slice(2)}`,
      predecessor_id: input.predecessor_id,
      successor_id: input.successor_id,
      dependency_type: input.dependency_type ?? 'FS',
      lag_minutes: input.lag_minutes ?? 0
    };
    deps.push(dep);
    saveLocalDeps(deps);
    return dep;
  }

  async deleteDependency(id: string): Promise<void> {
    if (this.backendMode === 'rust-backend') {
      try {
        await this.client.deleteTaskDependency(id);
        return;
      } catch {
        this.backendMode = 'browser-local';
      }
    }
    saveLocalDeps(loadLocalDeps().filter((d) => d.id !== id));
  }
}
