import type { Ticket, TimeEntry } from '$lib/transport/client';

export interface TicketTimeStats {
  estimatedMinutes: number;
  loggedMinutes: number;
  rafMinutes: number;
  isRafManual: boolean;
  /** Dépassement de charge : max(0, passé + RAF - estimé) lorsque estimé > 0 */
  overrunMinutes: number;
  /** Avancement déduit du temps (passé / (passé + RAF)) si disponible, sinon progress_percent */
  timeProgressPercent: number;
}

export interface GanttBarGeometry {
  scheduled: boolean;
  visible: boolean;
  leftPct: number;
  widthPct: number;
  clippedLeft: boolean;
  clippedRight: boolean;
}

/**
 * Formate une durée en minutes en libellé lisible (ex: 150 -> "2h30", 60 -> "1h", 45 -> "45m").
 */
export function formatMinutes(minutes: number | null | undefined): string {
  if (minutes === null || minutes === undefined || Number.isNaN(minutes) || minutes <= 0) {
    return '0h';
  }
  const rounded = Math.round(minutes);
  const h = Math.floor(rounded / 60);
  const m = rounded % 60;
  if (h === 0) return `${m}m`;
  if (m === 0) return `${h}h`;
  return `${h}h${String(m).padStart(2, '0')}`;
}

/**
 * Parse une saisie humaine de durée vers des minutes :
 * - "2h30" -> 150
 * - "2.5" ou "2,5h" -> 150 (en heures)
 * - "90m" ou "90min" -> 90
 * - "3h" -> 180
 * - "0" -> 0
 */
export function parseDurationToMinutes(raw: string): number | null {
  const s = raw.trim().toLowerCase().replace(',', '.');
  if (!s) return null;

  const hm = s.match(/^(\d+(?:\.\d+)?)\s*h\s*(\d+)?\s*m?(?:in)?$/);
  if (hm) {
    const hours = Number(hm[1]);
    const mins = hm[2] ? Number(hm[2]) : 0;
    if (!Number.isFinite(hours) || !Number.isFinite(mins)) return null;
    return Math.max(0, Math.round(hours * 60 + mins));
  }

  const minOnly = s.match(/^(\d+(?:\.\d+)?)\s*m(?:in)?$/);
  if (minOnly) {
    const mins = Number(minOnly[1]);
    return Number.isFinite(mins) ? Math.max(0, Math.round(mins)) : null;
  }

  const plainNum = Number(s);
  if (Number.isFinite(plainNum) && plainNum >= 0) {
    // Nombre seul = heures (ex: "1.5" -> 1h30, "4" -> 4h)
    return Math.round(plainNum * 60);
  }
  return null;
}

/**
 * Convertit un timestamp ISO vers la valeur attendue par `<input type="datetime-local">` en heure locale.
 */
export function toDateTimeLocalInput(iso: string | null | undefined): string {
  if (!iso) return '';
  const dt = new Date(iso);
  if (Number.isNaN(dt.getTime())) return '';
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${dt.getFullYear()}-${pad(dt.getMonth() + 1)}-${pad(dt.getDate())}T${pad(dt.getHours())}:${pad(dt.getMinutes())}`;
}

/**
 * Convertit une valeur `<input type="datetime-local">` (heure locale) en ISO UTC.
 */
export function fromDateTimeLocalInput(val: string): string | null {
  if (!val.trim()) return null;
  const dt = new Date(val);
  return Number.isNaN(dt.getTime()) ? null : dt.toISOString();
}

/**
 * Calcule les indicateurs Temps (Estimé, Passé, RAF, Dérive) d'un ticket.
 */
export function computeTicketTimeStats(
  ticket: Pick<Ticket, 'estimated_minutes' | 'remaining_minutes' | 'progress_percent'>,
  entries: TimeEntry[]
): TicketTimeStats {
  const estimatedMinutes = Math.max(0, ticket.estimated_minutes ?? 0);
  const loggedMinutes = entries.reduce((sum, e) => sum + Math.max(0, e.duration_minutes), 0);
  const isRafManual = ticket.remaining_minutes !== null && ticket.remaining_minutes !== undefined;
  const rafMinutes = isRafManual
    ? Math.max(0, ticket.remaining_minutes!)
    : Math.max(0, estimatedMinutes - loggedMinutes);

  const totalProjected = loggedMinutes + rafMinutes;
  const overrunMinutes =
    estimatedMinutes > 0 && totalProjected > estimatedMinutes
      ? totalProjected - estimatedMinutes
      : 0;

  const timeProgressPercent =
    totalProjected > 0 ? Math.min(100, Math.round((loggedMinutes / totalProjected) * 100)) : ticket.progress_percent;

  return {
    estimatedMinutes,
    loggedMinutes,
    rafMinutes,
    isRafManual,
    overrunMinutes,
    timeProgressPercent
  };
}

/**
 * Calcule la position exacte d'une barre Gantt sur une fenêtre `[windowStartMs, windowEndMs]`.
 * Retourne `scheduled: false` si la tâche n'a ni date de début ni date de fin (évite les fausses barres).
 */
export function computeGanttBarGeometry(
  task: Pick<Ticket, 'start_date' | 'due_date' | 'estimated_minutes' | 'is_milestone'>,
  windowStartMs: number,
  windowEndMs: number
): GanttBarGeometry {
  if (!task.start_date && !task.due_date) {
    return {
      scheduled: false,
      visible: false,
      leftPct: 0,
      widthPct: 0,
      clippedLeft: false,
      clippedRight: false
    };
  }

  const totalMs = Math.max(1, windowEndMs - windowStartMs);
  const defaultDurationMs = Math.max(
    60 * 60_000,
    (task.estimated_minutes ?? 8 * 60) * 60_000
  );

  const startTs = task.start_date
    ? new Date(task.start_date).getTime()
    : new Date(task.due_date!).getTime() - defaultDurationMs;

  const endTs = task.is_milestone
    ? startTs
    : task.due_date
      ? Math.max(startTs + 30 * 60_000, new Date(task.due_date).getTime())
      : startTs + defaultDurationMs;

  if (endTs < windowStartMs || startTs > windowEndMs) {
    return {
      scheduled: true,
      visible: false,
      leftPct: startTs < windowStartMs ? 0 : 100,
      widthPct: 0,
      clippedLeft: startTs < windowStartMs,
      clippedRight: endTs > windowEndMs
    };
  }

  const clampedStart = Math.max(windowStartMs, startTs);
  const clampedEnd = Math.min(windowEndMs, endTs);

  const leftPct = ((clampedStart - windowStartMs) / totalMs) * 100;
  const rawWidthPct = ((clampedEnd - clampedStart) / totalMs) * 100;
  const widthPct = task.is_milestone
    ? 0
    : Math.max(1.2, Math.min(100 - leftPct, rawWidthPct));

  return {
    scheduled: true,
    visible: true,
    leftPct,
    widthPct,
    clippedLeft: startTs < windowStartMs,
    clippedRight: endTs > windowEndMs
  };
}
