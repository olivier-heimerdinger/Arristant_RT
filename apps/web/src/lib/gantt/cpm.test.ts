import { describe, expect, it } from 'vitest';
import { computeClientCriticalPath, detectClientConflicts } from './cpm';
import type { TaskDependency, Ticket } from '$lib/transport/client';

function makeTask(id: string, code: string, start: string, due: string): Ticket {
  return {
    id,
    project_id: 'p1',
    code,
    title: code,
    description_md: '',
    ticket_type: 'task',
    priority: 'medium',
    column_id: 'c1',
    kanban_position: 0,
    source_page_id: null,
    start_date: start,
    due_date: due,
    estimated_minutes: null,
    progress_percent: 0,
    is_milestone: false,
    created_at: start,
    updated_at: start,
    deleted_at: null
  };
}

describe('Moteur Gantt / CPM (Chemin critique & Conflits)', () => {
  it('identifie le chemin critique le plus long', () => {
    const t1 = makeTask('t1', 'RT-1', '2026-12-01T09:00:00Z', '2026-12-03T18:00:00Z');
    const t2 = makeTask('t2', 'RT-2', '2026-12-04T09:00:00Z', '2026-12-08T18:00:00Z');
    const t3 = makeTask('t3', 'RT-3', '2026-12-01T09:00:00Z', '2026-12-02T12:00:00Z');
    const deps: TaskDependency[] = [
      { id: 'd1', predecessor_id: 't1', successor_id: 't2', dependency_type: 'FS', lag_minutes: 0 }
    ];

    const critical = computeClientCriticalPath([t1, t2, t3], deps);
    expect(critical).toEqual(['t1', 't2']);
  });

  it('détecte un conflit Fin-Début (FS)', () => {
    const t1 = makeTask('t1', 'RT-1', '2026-12-01T09:00:00Z', '2026-12-06T18:00:00Z');
    const t2 = makeTask('t2', 'RT-2', '2026-12-04T09:00:00Z', '2026-12-09T18:00:00Z');
    const deps: TaskDependency[] = [
      { id: 'd1', predecessor_id: 't1', successor_id: 't2', dependency_type: 'FS', lag_minutes: 0 }
    ];

    const conflicts = detectClientConflicts([t1, t2], deps);
    expect(conflicts).toHaveLength(1);
    expect(conflicts[0].message).toContain('RT-2');
  });
});
