<script lang="ts">
  import { onMount } from 'svelte';
  import { GanttRepositoryFacade } from '$lib/gantt/store';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import {
    computeGanttBarGeometry,
    computeTicketTimeStats,
    formatMinutes,
    fromDateTimeLocalInput,
    parseDurationToMinutes,
    toDateTimeLocalInput
  } from '$lib/tickets/time';
  import type {
    DependencyType,
    GanttSchedule,
    Project,
    Ticket,
    TimeCategory,
    TimeEntry
  } from '$lib/transport/client';

  const ganttStore = new GanttRepositoryFacade();
  const ticketStore = new TicketsRepositoryFacade();

  let projects = $state<Project[]>([]);
  let selectedProjectId = $state<string | null>(null);
  let schedule = $state<GanttSchedule>({
    tasks: [],
    dependencies: [],
    critical_task_ids: [],
    conflicts: []
  });
  let timeEntriesByTicket = $state<Record<string, TimeEntry[]>>({});
  let backendMode = $state<'rust-backend' | 'browser-local'>('rust-backend');

  /** 1 = Jour (24h horaire), 7 = Semaine, 14 = 2 sem., 30 = 1 mois, 90 = Trimestre */
  let horizonDays = $state(30);
  let windowOffsetDays = $state(0);
  let errorMsg = $state<string | null>(null);

  // Ajout dépendance
  let predId = $state('');
  let succId = $state('');
  let depType = $state<DependencyType>('FS');

  // Ajout jalon rapide
  let milestoneTitle = $state('');
  let milestoneDate = $state(toDateTimeLocalInput(new Date().toISOString()));

  // Ajout tâche rapide depuis le Gantt (avec gestion horaire + estimé)
  function defaultStartLocal(): string {
    const d = new Date();
    d.setHours(9, 0, 0, 0);
    return toDateTimeLocalInput(d.toISOString());
  }
  function defaultEndLocal(): string {
    const d = new Date(Date.now() + 2 * 86_400_000);
    d.setHours(18, 0, 0, 0);
    return toDateTimeLocalInput(d.toISOString());
  }

  let newTaskTitle = $state('');
  let newTaskStart = $state(defaultStartLocal());
  let newTaskEnd = $state(defaultEndLocal());
  let newTaskEstimate = $state('4h');
  let newTaskPriority = $state<'low' | 'medium' | 'high' | 'critical'>('medium');

  // Saisie rapide de temps passé sur une tâche depuis le Gantt
  let loggingTicketId = $state<string | null>(null);
  let quickLogDuration = $state('1h');
  let quickLogCategory = $state<TimeCategory>('dev');
  let quickLogNote = $state('');

  const HOUR_MS = 3_600_000;
  const DAY_MS = 86_400_000;

  let windowStart = $derived.by(() => {
    const dated = schedule.tasks
      .flatMap((t) => [t.start_date, t.due_date])
      .filter((d): d is string => Boolean(d))
      .map((d) => new Date(d).getTime())
      .filter((ts) => !Number.isNaN(ts));

    const minTs = dated.length > 0 ? Math.min(...dated) : Date.now();
    const base = new Date(minTs + windowOffsetDays * DAY_MS);

    if (horizonDays === 1) {
      base.setHours(0, 0, 0, 0);
    } else {
      const padDays = horizonDays <= 14 ? 1 : 2;
      base.setTime(base.getTime() - padDays * DAY_MS);
      base.setHours(0, 0, 0, 0);
    }
    return base;
  });

  let windowStartMs = $derived(windowStart.getTime());
  let windowEndMs = $derived(windowStartMs + horizonDays * DAY_MS);

  let nowMarkerPct = $derived.by(() => {
    const now = Date.now();
    if (now < windowStartMs || now > windowEndMs) return null;
    return ((now - windowStartMs) / (windowEndMs - windowStartMs)) * 100;
  });

  let criticalSet = $derived(new Set(schedule.critical_task_ids));

  interface TimelineCell {
    label: string;
    sublabel?: string;
    isWeekend: boolean;
    isToday: boolean;
  }

  let timelineCells = $derived.by<TimelineCell[]>(() => {
    const todayKey = new Date().toDateString();
    const cells: TimelineCell[] = [];

    if (horizonDays === 1) {
      const isToday = windowStart.toDateString() === todayKey;
      for (let h = 0; h < 24; h += 2) {
        cells.push({
          label: `${String(h).padStart(2, '0')}h`,
          isWeekend: h < 8 || h >= 18,
          isToday
        });
      }
      return cells;
    }

    if (horizonDays === 7) {
      for (let d = 0; d < 7; d++) {
        const dt = new Date(windowStartMs + d * DAY_MS);
        const wd = dt.getDay();
        cells.push({
          label: dt.toLocaleDateString('fr-FR', { weekday: 'short' }).replace('.', ''),
          sublabel: dt.toLocaleDateString('fr-FR', { day: '2-digit', month: '2-digit' }),
          isWeekend: wd === 0 || wd === 6,
          isToday: dt.toDateString() === todayKey
        });
      }
      return cells;
    }

    if (horizonDays === 14) {
      for (let d = 0; d < 14; d++) {
        const dt = new Date(windowStartMs + d * DAY_MS);
        const wd = dt.getDay();
        cells.push({
          label: dt.toLocaleDateString('fr-FR', { day: '2-digit' }),
          sublabel: dt.toLocaleDateString('fr-FR', { weekday: 'narrow' }),
          isWeekend: wd === 0 || wd === 6,
          isToday: dt.toDateString() === todayKey
        });
      }
      return cells;
    }

    const step = horizonDays <= 30 ? 2 : 10;
    for (let d = 0; d < horizonDays; d += step) {
      const dt = new Date(windowStartMs + d * DAY_MS);
      cells.push({
        label: dt.toLocaleDateString('fr-FR', { day: '2-digit', month: 'short' }),
        isWeekend: false,
        isToday: dt.toDateString() === todayKey
      });
    }
    return cells;
  });

  let projectTimeTotals = $derived.by(() => {
    let estimated = 0;
    let logged = 0;
    let raf = 0;
    let overrun = 0;
    for (const task of schedule.tasks) {
      const st = computeTicketTimeStats(task, timeEntriesByTicket[task.id] ?? []);
      estimated += st.estimatedMinutes;
      logged += st.loggedMinutes;
      raf += st.rafMinutes;
      overrun += st.overrunMinutes;
    }
    return { estimated, logged, raf, overrun };
  });

  async function loadProjects() {
    projects = await ticketStore.listProjects();
    if (!selectedProjectId && projects.length > 0) {
      await selectProject(projects[0].id);
    }
  }

  async function selectProject(projectId: string) {
    selectedProjectId = projectId;
    windowOffsetDays = 0;
    await refreshSchedule();
  }

  async function refreshSchedule() {
    if (!selectedProjectId) return;
    errorMsg = null;
    schedule = await ganttStore.getSchedule(selectedProjectId);
    backendMode = ganttStore.backendMode;

    const entriesList = await Promise.all(
      schedule.tasks.map(async (t) => {
        const list = await ticketStore.listTimeEntries(t.id).catch(() => [] as TimeEntry[]);
        return [t.id, list] as const;
      })
    );
    timeEntriesByTicket = Object.fromEntries(entriesList);
  }

  async function updateTaskField(task: Ticket, patch: Parameters<typeof ticketStore.updateTicket>[1]) {
    await ticketStore.updateTicket(task.id, patch);
    await refreshSchedule();
  }

  async function handleEstimateChange(task: Ticket, raw: string) {
    const mins = parseDurationToMinutes(raw);
    if (mins === null) return;
    await updateTaskField(task, { estimated_minutes: mins });
  }

  async function handleRafChange(task: Ticket, raw: string) {
    const trimmed = raw.trim();
    if (!trimmed) {
      // Champ vidé => retour au calcul automatique Estimé - Passé
      await updateTaskField(task, { remaining_minutes: null });
      return;
    }
    const mins = parseDurationToMinutes(trimmed);
    if (mins === null) return;
    await updateTaskField(task, { remaining_minutes: mins });
  }

  async function handleQuickLogTime(e: SubmitEvent, task: Ticket) {
    e.preventDefault();
    const mins = parseDurationToMinutes(quickLogDuration);
    if (!mins || mins <= 0) return;
    await ticketStore.logTime({
      ticket_id: task.id,
      category: quickLogCategory,
      duration_minutes: mins,
      note: quickLogNote.trim() || null
    });
    quickLogNote = '';
    loggingTicketId = null;
    await refreshSchedule();
  }

  async function handleAddMilestone(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedProjectId || !milestoneTitle.trim()) return;
    const iso = fromDateTimeLocalInput(milestoneDate) ?? new Date().toISOString();
    await ticketStore.createTicket({
      project_id: selectedProjectId,
      title: milestoneTitle.trim(),
      ticket_type: 'milestone',
      priority: 'high',
      start_date: iso,
      due_date: iso,
      is_milestone: true
    });
    milestoneTitle = '';
    await refreshSchedule();
  }

  async function handleAddTaskFromGantt(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedProjectId || !newTaskTitle.trim()) return;
    const startIso = fromDateTimeLocalInput(newTaskStart);
    const endIso = fromDateTimeLocalInput(newTaskEnd);
    const estMins = parseDurationToMinutes(newTaskEstimate);
    await ticketStore.createTicket({
      project_id: selectedProjectId,
      title: newTaskTitle.trim(),
      ticket_type: 'task',
      priority: newTaskPriority,
      start_date: startIso,
      due_date: endIso,
      estimated_minutes: estMins,
      is_milestone: false
    });
    newTaskTitle = '';
    await refreshSchedule();
  }

  async function handleAddDependency(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedProjectId || !predId || !succId) return;
    errorMsg = null;
    try {
      await ganttStore.createDependency({
        project_id: selectedProjectId,
        predecessor_id: predId,
        successor_id: succId,
        dependency_type: depType
      });
      await refreshSchedule();
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur lors de la création de la dépendance.';
    }
  }

  async function handleDeleteDependency(id: string) {
    await ganttStore.deleteDependency(id);
    await refreshSchedule();
  }

  function taskLabel(id: string): string {
    const t = schedule.tasks.find((x) => x.id === id);
    return t ? `${t.code} (${t.title})` : id.slice(0, 8);
  }

  function shiftWindow(direction: -1 | 0 | 1) {
    if (direction === 0) {
      windowOffsetDays = 0;
      return;
    }
    const step = horizonDays === 1 ? 1 : Math.max(1, Math.round(horizonDays / 2));
    windowOffsetDays += direction * step;
  }

  onMount(() => {
    void loadProjects();
  });
</script>

<section style="display: flex; flex-direction: column; gap: 1rem;">
  <header style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;">
    <div style="display: flex; align-items: center; gap: 0.75rem;">
      <h1 style="margin: 0; font-size: 1.5rem;">Planification (MS Project / Gantt)</h1>
      <span class="rt-badge-soon">
        {backendMode === 'rust-backend' ? 'Backend Rust' : 'Mode Local'}
      </span>
    </div>

    <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;">
      {#if projects.length > 0}
        <select
          class="uk-select uk-form-small"
          style="width: auto;"
          value={selectedProjectId ?? ''}
          onchange={(e) => selectProject((e.currentTarget as HTMLSelectElement).value)}
          aria-label="Sélectionner un projet"
        >
          {#each projects as p (p.id)}
            <option value={p.id}>{p.key} — {p.name}</option>
          {/each}
        </select>
      {/if}

      <div role="group" aria-label="Navigation fenêtre temporelle" style="display: flex; gap: 0.2rem;">
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => shiftWindow(-1)} title="Reculer la fenêtre">◀</button>
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => shiftWindow(0)} title="Recentrer sur les tâches">Auto</button>
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => shiftWindow(1)} title="Avancer la fenêtre">▶</button>
      </div>

      <div role="group" aria-label="Échelle temporelle" style="display: flex; gap: 0.2rem; flex-wrap: wrap;">
        {#each [
          { days: 1, label: 'Jour (h)' },
          { days: 7, label: '1 semaine' },
          { days: 14, label: '2 sem.' },
          { days: 30, label: '1 mois' },
          { days: 90, label: 'Trimestre' }
        ] as z}
          <button
            type="button"
            class="uk-button uk-button-small"
            class:uk-button-primary={horizonDays === z.days}
            class:uk-button-default={horizonDays !== z.days}
            onclick={() => (horizonDays = z.days)}
          >
            {z.label}
          </button>
        {/each}
      </div>
    </div>
  </header>

  {#if errorMsg}
    <div class="uk-alert-warning" style="padding: 0.75rem 1rem; border-radius: 8px;" role="alert">
      {errorMsg}
    </div>
  {/if}

  {#if schedule.conflicts.length > 0}
    <div class="uk-alert-warning" style="padding: 0.85rem 1rem; border-radius: 8px;" role="alert">
      <strong>Conflits de planification détectés ({schedule.conflicts.length}) :</strong>
      <ul style="margin: 0.35rem 0 0; padding-left: 1.25rem;">
        {#each schedule.conflicts as c}
          <li>{c.message}</li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if projects.length === 0}
    <div class="rt-card">
      Créez d'abord un projet dans le <a href="/">Tableau de bord R.T.</a> pour planifier vos tâches.
    </div>
  {:else}
    <!-- Création rapide d'une tâche directement depuis le Gantt (Date/Heure + Estimé) -->
    <form onsubmit={handleAddTaskFromGantt} class="rt-card" style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; padding: 0.75rem 1rem;">
      <strong>+ Tâche :</strong>
      <input class="uk-input uk-form-small" style="flex: 1; min-width: 170px;" type="text" placeholder="Ex: Configurer sauvegarde RustFS" bind:value={newTaskTitle} required />
      <input class="uk-input uk-form-small" style="width: auto;" type="datetime-local" bind:value={newTaskStart} required aria-label="Début (date et heure)" />
      <input class="uk-input uk-form-small" style="width: auto;" type="datetime-local" bind:value={newTaskEnd} required aria-label="Fin (date et heure)" />
      <input class="uk-input uk-form-small" style="width: 78px;" type="text" bind:value={newTaskEstimate} placeholder="Estimé" title="Temps estimé (ex: 4h, 2h30, 45m)" aria-label="Temps estimé" />
      <select class="uk-select uk-form-small" style="width: auto;" bind:value={newTaskPriority} aria-label="Priorité nouvelle tâche">
        <option value="low">Basse</option>
        <option value="medium">Moyenne</option>
        <option value="high">Haute</option>
        <option value="critical">Critique</option>
      </select>
      <button class="uk-button uk-button-primary uk-button-small" type="submit">+ Ajouter tâche</button>
    </form>

    <!-- Création rapide d'un jalon -->
    <form onsubmit={handleAddMilestone} class="rt-card" style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; padding: 0.75rem 1rem;">
      <strong>◆ Jalon :</strong>
      <input class="uk-input uk-form-small" style="flex: 1; min-width: 190px;" type="text" placeholder="Ex: Mise en production v1.2" bind:value={milestoneTitle} required />
      <input class="uk-input uk-form-small" style="width: auto;" type="datetime-local" bind:value={milestoneDate} required />
      <button class="uk-button uk-button-primary uk-button-small" type="submit">+ Jalon</button>
      <span style="margin-left: auto; font-size: 0.78rem; color: var(--rt-muted);">
        {#if horizonDays === 1}
          Vue horaire du <strong>{windowStart.toLocaleDateString('fr-FR')}</strong> ·
        {/if}
        <span style="color: #e53e3e; font-weight: 700;">■ Critique</span> · <span style="color: #ecc94b; font-weight: 700;">◆ Jalon</span> · <span style="color: #e53e3e;">│ Maintenant</span>
      </span>
    </form>

    <!-- Grille Gantt avec Gestion Horaire, Temps Passé & RAF -->
    <div class="rt-card" style="padding: 0; overflow-x: auto;">
      <div class="gantt-grid gantt-header">
        <div>Tâche</div>
        <div>Début (date/h)</div>
        <div>Fin (date/h)</div>
        <div title="Temps estimé (ex: 4h, 2h30)">Estimé</div>
        <div title="Temps passé cumulé (+ saisie rapide)">Passé</div>
        <div title="Reste À Faire (auto = Estimé - Passé, ou saisie manuelle)">RAF</div>
        <div>%</div>
        <div
          class="gantt-timeline-header-grid"
          style="grid-template-columns: repeat({timelineCells.length}, minmax(0, 1fr));"
        >
          {#each timelineCells as cell}
            <div
              class="gantt-header-cell"
              class:is-weekend={cell.isWeekend}
              class:is-today={cell.isToday}
            >
              <span>{cell.label}</span>
              {#if cell.sublabel}
                <span class="gantt-header-sub">{cell.sublabel}</span>
              {/if}
            </div>
          {/each}
        </div>
      </div>

      {#if schedule.tasks.length === 0}
        <p style="padding: 1.5rem; margin: 0; color: var(--rt-muted);">
          Aucune tâche dans ce projet. Créez des tickets dans <a href="/kanban">Kanban</a> ou ajoutez une tâche ci-dessus.
        </p>
      {:else}
        {#each schedule.tasks as task (task.id)}
          {@const geo = computeGanttBarGeometry(task, windowStartMs, windowEndMs)}
          {@const isCritical = criticalSet.has(task.id)}
          {@const stats = computeTicketTimeStats(task, timeEntriesByTicket[task.id] ?? [])}
          <div class="gantt-grid gantt-row">
            <div style="display: flex; align-items: center; gap: 0.35rem; min-width: 0;">
              <a href={`/kanban?project=${encodeURIComponent(task.project_id)}&ticket=${encodeURIComponent(task.id)}`} style="text-decoration: none;">
                <code>{task.code}</code>
              </a>
              <span style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.86rem;" title={task.title}>
                {task.is_milestone ? '◆ ' : ''}{task.title}
              </span>
            </div>

            <div>
              <input
                class="uk-input uk-form-small gantt-dt-input"
                type="datetime-local"
                value={toDateTimeLocalInput(task.start_date)}
                onchange={(e) => {
                  const iso = fromDateTimeLocalInput((e.currentTarget as HTMLInputElement).value);
                  if (iso) void updateTaskField(task, { start_date: iso });
                }}
                aria-label="Date et heure de début {task.code}"
              />
            </div>

            <div>
              <input
                class="uk-input uk-form-small gantt-dt-input"
                type="datetime-local"
                value={toDateTimeLocalInput(task.due_date)}
                onchange={(e) => {
                  const iso = fromDateTimeLocalInput((e.currentTarget as HTMLInputElement).value);
                  if (iso) void updateTaskField(task, { due_date: iso });
                }}
                aria-label="Date et heure de fin {task.code}"
              />
            </div>

            <div>
              <input
                class="uk-input uk-form-small gantt-dur-input"
                type="text"
                value={stats.estimatedMinutes > 0 ? formatMinutes(stats.estimatedMinutes) : ''}
                placeholder="0h"
                onchange={(e) => void handleEstimateChange(task, (e.currentTarget as HTMLInputElement).value)}
                title="Temps estimé (ex: 4h, 2h30, 45m)"
                aria-label="Temps estimé {task.code}"
              />
            </div>

            <div style="display: flex; align-items: center; gap: 0.25rem;">
              <span style="font-size: 0.82rem; font-weight: 600;">{formatMinutes(stats.loggedMinutes)}</span>
              <button
                type="button"
                class="mini-log-btn"
                title="Ajouter du temps passé sur {task.code}"
                onclick={() => (loggingTicketId = loggingTicketId === task.id ? null : task.id)}
              >
                +
              </button>
            </div>

            <div style="display: flex; flex-direction: column; gap: 0.1rem;">
              <input
                class="uk-input uk-form-small gantt-dur-input"
                class:raf-overrun={stats.overrunMinutes > 0}
                type="text"
                value={formatMinutes(stats.rafMinutes)}
                onchange={(e) => void handleRafChange(task, (e.currentTarget as HTMLInputElement).value)}
                title={stats.isRafManual
                  ? 'RAF manuel (vider le champ pour revenir en calcul auto Estimé - Passé)'
                  : 'RAF automatique (Estimé - Passé) — saisissez une valeur pour ajuster'}
                aria-label="RAF {task.code}"
              />
              {#if stats.overrunMinutes > 0}
                <span style="font-size: 0.68rem; color: #f0506e; font-weight: 600;">
                  +{formatMinutes(stats.overrunMinutes)} dérive
                </span>
              {/if}
            </div>

            <div>
              <input
                class="uk-input uk-form-small"
                type="number"
                min="0"
                max="100"
                value={task.progress_percent}
                onchange={(e) =>
                  void updateTaskField(task, {
                    progress_percent: Number((e.currentTarget as HTMLInputElement).value)
                  })}
                aria-label="Avancement {task.code}"
              />
            </div>

            <div class="gantt-track">
              <!-- Grille calendrier 1:1 alignée sur les colonnes d'en-tête -->
              <div
                class="gantt-cells-bg"
                style="grid-template-columns: repeat({timelineCells.length}, minmax(0, 1fr));"
              >
                {#each timelineCells as cell}
                  <div
                    class="gantt-cell"
                    class:is-weekend={cell.isWeekend}
                    class:is-today={cell.isToday}
                  ></div>
                {/each}
              </div>

              {#if nowMarkerPct !== null}
                <div class="gantt-now-line" style="left: {nowMarkerPct}%;" title="Maintenant"></div>
              {/if}

              {#if !geo.scheduled}
                <span class="gantt-unscheduled">Non planifiée — saisir Début / Fin</span>
              {:else if !geo.visible}
                <span class="gantt-unscheduled">
                  {geo.clippedLeft ? '◀ Hors fenêtre (avant)' : 'Hors fenêtre (après) ▶'}
                </span>
              {:else if task.is_milestone}
                <div
                  class="gantt-milestone"
                  class:critical={isCritical}
                  style="left: {geo.leftPct}%;"
                  title="Jalon : {task.title} ({new Date(task.start_date || task.due_date || '').toLocaleString('fr-FR')})"
                ></div>
              {:else}
                <div
                  class="gantt-bar"
                  class:critical={isCritical}
                  style="left: {geo.leftPct}%; width: {geo.widthPct}%;"
                  title="{task.code} — {task.title} | Est. {formatMinutes(stats.estimatedMinutes)} · Passé {formatMinutes(stats.loggedMinutes)} · RAF {formatMinutes(stats.rafMinutes)} ({task.progress_percent}%)"
                >
                  <div class="gantt-bar-progress" style="width: {task.progress_percent}%;"></div>
                </div>
              {/if}
            </div>
          </div>

          {#if loggingTicketId === task.id}
            <form onsubmit={(e) => handleQuickLogTime(e, task)} class="gantt-quick-log">
              <strong style="font-size: 0.82rem;">⏱ Temps passé sur <code>{task.code}</code> :</strong>
              <input class="uk-input uk-form-small" style="width: 85px;" type="text" bind:value={quickLogDuration} placeholder="1h30" required />
              <select class="uk-select uk-form-small" style="width: auto;" bind:value={quickLogCategory}>
                <option value="dev">Développement</option>
                <option value="support">Support</option>
                <option value="architecture">Architecture</option>
                <option value="meeting">Réunion</option>
                <option value="doc">Documentation</option>
              </select>
              <input class="uk-input uk-form-small" style="flex: 1; min-width: 150px;" type="text" bind:value={quickLogNote} placeholder="Note (optionnel)" />
              <button type="submit" class="uk-button uk-button-primary uk-button-small">Enregistrer</button>
              <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (loggingTicketId = null)}>Annuler</button>
            </form>
          {/if}
        {/each}

        <!-- Ligne Total Projet (Estimé / Passé / RAF / Dérive) -->
        <div class="gantt-grid gantt-totals">
          <div><strong>Total Projet ({schedule.tasks.length} tâches)</strong></div>
          <div></div>
          <div></div>
          <div><strong>{formatMinutes(projectTimeTotals.estimated)}</strong></div>
          <div><strong>{formatMinutes(projectTimeTotals.logged)}</strong></div>
          <div>
            <strong>{formatMinutes(projectTimeTotals.raf)}</strong>
            {#if projectTimeTotals.overrun > 0}
              <span style="font-size: 0.72rem; color: #f0506e; margin-left: 0.25rem;">
                (+{formatMinutes(projectTimeTotals.overrun)})
              </span>
            {/if}
          </div>
          <div></div>
          <div style="font-size: 0.8rem; color: var(--rt-muted);">
            Charge totale projetée : <strong>{formatMinutes(projectTimeTotals.logged + projectTimeTotals.raf)}</strong>
          </div>
        </div>
      {/if}
    </div>

    <!-- Gestion des dépendances -->
    <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.75rem;">
      <h2 style="margin: 0; font-size: 1rem;">Dépendances entre tâches (FS / SS / FF / SF)</h2>

      <form onsubmit={handleAddDependency} style="display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;">
        <select class="uk-select uk-form-small" style="width: auto;" bind:value={predId} required>
          <option value="">Prédécesseur…</option>
          {#each schedule.tasks as t (t.id)}
            <option value={t.id}>{t.code} — {t.title}</option>
          {/each}
        </select>

        <select class="uk-select uk-form-small" style="width: auto;" bind:value={depType}>
          <option value="FS">Fin → Début (FS)</option>
          <option value="SS">Début → Début (SS)</option>
          <option value="FF">Fin → Fin (FF)</option>
          <option value="SF">Début → Fin (SF)</option>
        </select>

        <select class="uk-select uk-form-small" style="width: auto;" bind:value={succId} required>
          <option value="">Successeur…</option>
          {#each schedule.tasks as t (t.id)}
            <option value={t.id}>{t.code} — {t.title}</option>
          {/each}
        </select>

        <button class="uk-button uk-button-primary uk-button-small" type="submit">
          Lier
        </button>
      </form>

      {#if schedule.dependencies.length > 0}
        <ul class="uk-list uk-list-divider" style="margin: 0; font-size: 0.88rem;">
          {#each schedule.dependencies as dep (dep.id)}
            <li style="display: flex; justify-content: space-between; align-items: center; gap: 0.5rem;">
              <span>
                <strong>{taskLabel(dep.predecessor_id)}</strong>
                <code>{dep.dependency_type}</code> →
                <strong>{taskLabel(dep.successor_id)}</strong>
              </span>
              <button
                type="button"
                class="uk-button uk-button-danger uk-button-small"
                onclick={() => handleDeleteDependency(dep.id)}
              >
                Supprimer
              </button>
            </li>
          {/each}
        </ul>
      {:else}
        <p style="margin: 0; font-size: 0.85rem; color: var(--rt-muted);">
          Aucune dépendance définie. Liez deux tâches pour calculer automatiquement le chemin critique et détecter les conflits.
        </p>
      {/if}
    </div>
  {/if}
</section>

<style>
  .gantt-grid {
    display: grid;
    grid-template-columns: 205px 168px 168px 66px 76px 76px 56px minmax(320px, 1fr);
    gap: 0.4rem;
    align-items: center;
    padding: 0.5rem 0.75rem;
    border-bottom: 1px solid var(--rt-border);
    min-width: 1180px;
  }

  .gantt-header {
    background: var(--rt-surface-alt);
    font-weight: 600;
    font-size: 0.8rem;
    color: var(--rt-muted);
  }

  .gantt-totals {
    background: var(--rt-surface-alt);
    font-size: 0.84rem;
    border-bottom: none;
  }

  .gantt-dt-input {
    font-size: 0.75rem;
    padding: 0 0.3rem;
  }

  .gantt-dur-input {
    font-size: 0.8rem;
    padding: 0 0.35rem;
    text-align: center;
  }

  .raf-overrun {
    border-color: #f0506e !important;
  }

  .mini-log-btn {
    border: 1px solid var(--rt-border);
    background: var(--rt-surface-alt);
    color: var(--rt-heading);
    border-radius: 4px;
    cursor: pointer;
    padding: 0.05rem 0.35rem;
    font-size: 0.8rem;
    font-weight: 700;
  }

  .mini-log-btn:hover {
    border-color: var(--rt-accent);
  }

  .gantt-quick-log {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.45rem;
    padding: 0.55rem 0.85rem;
    background: var(--rt-surface-alt);
    border-bottom: 1px solid var(--rt-border);
  }

  .gantt-timeline-header-grid {
    display: grid;
    border: 1px solid var(--rt-border);
    border-radius: 6px 6px 0 0;
    overflow: hidden;
    background: var(--rt-surface);
  }

  .gantt-header-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 0.2rem 0.1rem;
    font-size: 0.7rem;
    line-height: 1.15;
    border-right: 1px solid var(--rt-border);
    text-transform: capitalize;
    white-space: nowrap;
    overflow: hidden;
  }

  .gantt-header-cell:last-child {
    border-right: none;
  }

  .gantt-header-sub {
    font-size: 0.64rem;
    opacity: 0.8;
    font-weight: 400;
  }

  .gantt-header-cell.is-weekend,
  .gantt-cell.is-weekend {
    background: color-mix(in srgb, var(--rt-muted) 10%, transparent);
  }

  .gantt-header-cell.is-today,
  .gantt-cell.is-today {
    background: color-mix(in srgb, var(--rt-accent) 12%, transparent);
    color: var(--rt-heading);
  }

  .gantt-track {
    position: relative;
    height: 32px;
    background: var(--rt-bg);
    border: 1px solid var(--rt-border);
    border-radius: 4px;
    overflow: hidden;
  }

  .gantt-cells-bg {
    position: absolute;
    inset: 0;
    display: grid;
    pointer-events: none;
  }

  .gantt-cell {
    border-right: 1px solid color-mix(in srgb, var(--rt-border) 75%, transparent);
    height: 100%;
  }

  .gantt-cell:last-child {
    border-right: none;
  }

  .gantt-now-line {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: rgba(229, 62, 62, 0.75);
    z-index: 3;
    pointer-events: none;
  }

  .gantt-unscheduled {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.72rem;
    color: var(--rt-muted);
    font-style: italic;
  }

  .gantt-bar {
    position: absolute;
    top: 5px;
    height: 16px;
    background: color-mix(in srgb, var(--rt-accent) 35%, transparent);
    border: 1px solid var(--rt-accent);
    border-radius: 4px;
    overflow: hidden;
    z-index: 2;
  }

  .gantt-bar.critical {
    border-color: #e53e3e;
    background: rgba(229, 62, 62, 0.25);
  }

  .gantt-bar-progress {
    height: 100%;
    background: var(--rt-accent);
  }

  .gantt-bar.critical .gantt-bar-progress {
    background: #e53e3e;
  }

  .gantt-milestone {
    position: absolute;
    top: 6px;
    width: 14px;
    height: 14px;
    background: #ecc94b;
    border: 2px solid #975a16;
    transform: translateX(-50%) rotate(45deg);
    z-index: 2;
  }

  .gantt-milestone.critical {
    border-color: #e53e3e;
  }
</style>
