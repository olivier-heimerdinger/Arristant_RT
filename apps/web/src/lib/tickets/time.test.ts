import { describe, expect, it } from 'vitest';
import {
  computeGanttBarGeometry,
  computeTicketTimeStats,
  formatMinutes,
  parseDurationToMinutes
} from './time';

describe('time, RAF & Gantt bar geometry', () => {
  it('parse et formate les durées horaires (h, h:m, min, décimales)', () => {
    expect(parseDurationToMinutes('2h30')).toBe(150);
    expect(parseDurationToMinutes('2.5')).toBe(150);
    expect(parseDurationToMinutes('1,5h')).toBe(90);
    expect(parseDurationToMinutes('45m')).toBe(45);
    expect(parseDurationToMinutes('0')).toBe(0);

    expect(formatMinutes(150)).toBe('2h30');
    expect(formatMinutes(60)).toBe('1h');
    expect(formatMinutes(45)).toBe('45m');
    expect(formatMinutes(0)).toBe('0h');
  });

  it('calcule automatiquement le RAF, la dérive et le mode RAF manuel', () => {
    const auto = computeTicketTimeStats(
      { estimated_minutes: 240, remaining_minutes: null, progress_percent: 0 },
      [{ id: '1', ticket_id: 't', category: 'dev', duration_minutes: 90, note: null, logged_at: '' }]
    );
    expect(auto.estimatedMinutes).toBe(240);
    expect(auto.loggedMinutes).toBe(90);
    expect(auto.rafMinutes).toBe(150);
    expect(auto.overrunMinutes).toBe(0);
    expect(auto.isRafManual).toBe(false);

    const manualOverrun = computeTicketTimeStats(
      { estimated_minutes: 240, remaining_minutes: 210, progress_percent: 0 },
      [{ id: '1', ticket_id: 't', category: 'dev', duration_minutes: 90, note: null, logged_at: '' }]
    );
    expect(manualOverrun.rafMinutes).toBe(210);
    expect(manualOverrun.overrunMinutes).toBe(60); // 90 + 210 - 240
    expect(manualOverrun.isRafManual).toBe(true);
  });

  it('ne dessine pas de fausse barre si une tâche n’a pas de dates et positionne exactement les dates', () => {
    const winStart = new Date('2026-12-05T00:00:00Z').getTime();
    const winEnd = new Date('2026-12-15T00:00:00Z').getTime(); // 10 jours

    const unscheduled = computeGanttBarGeometry(
      { start_date: null, due_date: null, estimated_minutes: null, is_milestone: false },
      winStart,
      winEnd
    );
    expect(unscheduled.scheduled).toBe(false);
    expect(unscheduled.visible).toBe(false);

    const exact = computeGanttBarGeometry(
      {
        start_date: '2026-12-07T00:00:00Z', // +2 jours => 20%
        due_date: '2026-12-10T00:00:00Z', // 3 jours => 30%
        estimated_minutes: null,
        is_milestone: false
      },
      winStart,
      winEnd
    );
    expect(exact.scheduled).toBe(true);
    expect(exact.visible).toBe(true);
    expect(exact.leftPct).toBeCloseTo(20, 4);
    expect(exact.widthPct).toBeCloseTo(30, 4);
  });
});
