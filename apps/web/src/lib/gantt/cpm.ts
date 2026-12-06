import type { ScheduleConflict, TaskDependency, Ticket } from '$lib/transport/client';

/**
 * Calcul côté client (utilisé en mode local navigateur hors backend Rust)
 * aligné sur le moteur Rust `core-application::gantt`.
 */
export function computeClientCriticalPath(tasks: Ticket[], deps: TaskDependency[]): string[] {
  if (tasks.length === 0) return [];

  const dur = new Map<string, number>();
  const succ = new Map<string, string[]>();
  const inDeg = new Map<string, number>();

  for (const t of tasks) {
    let mins = t.estimated_minutes ?? 480;
    if (t.is_milestone) {
      mins = 0;
    } else if (t.start_date && t.due_date) {
      const diff = (new Date(t.due_date).getTime() - new Date(t.start_date).getTime()) / 60000;
      if (diff > 0) mins = diff;
    }
    dur.set(t.id, Math.max(t.is_milestone ? 0 : 60, mins));
    succ.set(t.id, []);
    inDeg.set(t.id, 0);
  }

  for (const d of deps) {
    if (dur.has(d.predecessor_id) && dur.has(d.successor_id)) {
      succ.get(d.predecessor_id)!.push(d.successor_id);
      inDeg.set(d.successor_id, (inDeg.get(d.successor_id) ?? 0) + 1);
    }
  }

  const queue: string[] = [];
  for (const [id, deg] of inDeg) {
    if (deg === 0) queue.push(id);
  }

  const topo: string[] = [];
  while (queue.length > 0) {
    const u = queue.pop()!;
    topo.push(u);
    for (const v of succ.get(u) ?? []) {
      const next = (inDeg.get(v) ?? 1) - 1;
      inDeg.set(v, next);
      if (next === 0) queue.push(v);
    }
  }

  const dist = new Map<string, number>();
  const prev = new Map<string, string>();

  for (const u of topo) {
    const base = dist.get(u) ?? dur.get(u) ?? 0;
    dist.set(u, base);
    for (const v of succ.get(u) ?? []) {
      const cand = base + (dur.get(v) ?? 0);
      if (cand > (dist.get(v) ?? -1)) {
        dist.set(v, cand);
        prev.set(v, u);
      }
    }
  }

  let endNode: string | null = null;
  let maxDist = -1;
  for (const [id, d] of dist) {
    if (d > maxDist) {
      maxDist = d;
      endNode = id;
    }
  }

  if (!endNode) return [];
  const path: string[] = [endNode];
  let curr = endNode;
  while (prev.has(curr)) {
    curr = prev.get(curr)!;
    path.push(curr);
  }
  return path.reverse();
}

export function detectClientConflicts(tasks: Ticket[], deps: TaskDependency[]): ScheduleConflict[] {
  const byId = new Map(tasks.map((t) => [t.id, t]));
  const conflicts: ScheduleConflict[] = [];
  for (const d of deps) {
    const pred = byId.get(d.predecessor_id);
    const succ = byId.get(d.successor_id);
    if (!pred || !succ) continue;
    if (d.dependency_type === 'FS' && pred.due_date && succ.start_date) {
      if (new Date(succ.start_date) < new Date(pred.due_date)) {
        conflicts.push({
          predecessor_id: pred.id,
          successor_id: succ.id,
          message: `Conflit FS : ${succ.code} démarre avant la fin de ${pred.code}`
        });
      }
    }
  }
  return conflicts;
}
