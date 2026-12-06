<script lang="ts">
  import { onMount } from 'svelte';
  import { GanttRepositoryFacade } from '$lib/gantt/store';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import type {
    DependencyType,
    GanttSchedule,
    Project,
    Ticket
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
  let backendMode = $state<'rust-backend' | 'browser-local'>('rust-backend');
  let horizonDays = $state(30);
  let errorMsg = $state<string | null>(null);

  // Ajout dépendance
  let predId = $state('');
  let succId = $state('');
  let depType = $state<DependencyType>('FS');

  // Ajout jalon rapide
  let milestoneTitle = $state('');
  let milestoneDate = $state(new Date().toISOString().slice(0, 10));

  // Ajout tâche rapide depuis le Gantt (REC-03)
  let newTaskTitle = $state('');
  let newTaskStart = $state(new Date().toISOString().slice(0, 10));
  let newTaskEnd = $state(new Date(Date.now() + 3 * 86_400_000).toISOString().slice(0, 10));
  let newTaskPriority = $state<'low' | 'medium' | 'high' | 'critical'>('medium');

  const DAY_MS = 86_400_000;

  let windowStart = $derived.by(() => {
    const dated = schedule.tasks
      .map((t) => t.start_date)
      .filter((d): d is string => Boolean(d))
      .map((d) => new Date(d).getTime());
    const minTs = dated.length > 0 ? Math.min(...dated) : Date.now();
    const base = new Date(minTs - 2 * DAY_MS);
    base.setHours(0, 0, 0, 0);
    return base;
  });

  let criticalSet = $derived(new Set(schedule.critical_task_ids));

  let headerTicks = $derived.by(() => {
    const ticks: Array<{ label: string; leftPct: number }> = [];
    const step = horizonDays <= 14 ? 1 : horizonDays <= 30 ? 3 : 10;
    for (let d = 0; d < horizonDays; d += step) {
      const dt = new Date(windowStart.getTime() + d * DAY_MS);
      ticks.push({
        label: dt.toLocaleDateString('fr-FR', { day: '2-digit', month: 'short' }),
        leftPct: (d / horizonDays) * 100
      });
    }
    return ticks;
  });

  function toDateInput(iso: string | null): string {
    return iso ? iso.slice(0, 10) : '';
  }

  function barGeometry(task: Ticket): { leftPct: number; widthPct: number } {
    const startTs = task.start_date
      ? new Date(task.start_date).getTime()
      : new Date(task.created_at).getTime();
    const endTs = task.is_milestone
      ? startTs + DAY_MS
      : task.due_date
        ? new Date(task.due_date).getTime()
        : startTs + 3 * DAY_MS;

    const totalMs = horizonDays * DAY_MS;
    const rawLeft = ((startTs - windowStart.getTime()) / totalMs) * 100;
    const rawWidth = (Math.max(DAY_MS, endTs - startTs) / totalMs) * 100;

    return {
      leftPct: Math.max(0, Math.min(96, rawLeft)),
      widthPct: Math.max(2.5, Math.min(100 - Math.max(0, rawLeft), rawWidth))
    };
  }

  async function loadProjects() {
    projects = await ticketStore.listProjects();
    if (!selectedProjectId && projects.length > 0) {
      await selectProject(projects[0].id);
    }
  }

  async function selectProject(projectId: string) {
    selectedProjectId = projectId;
    await refreshSchedule();
  }

  async function refreshSchedule() {
    if (!selectedProjectId) return;
    errorMsg = null;
    schedule = await ganttStore.getSchedule(selectedProjectId);
    backendMode = ganttStore.backendMode;
  }

  async function updateTaskField(task: Ticket, patch: Parameters<typeof ticketStore.updateTicket>[1]) {
    await ticketStore.updateTicket(task.id, patch);
    await refreshSchedule();
  }

  async function handleAddMilestone(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedProjectId || !milestoneTitle.trim()) return;
    const iso = new Date(`${milestoneDate}T09:00:00Z`).toISOString();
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
    const startIso = new Date(`${newTaskStart}T09:00:00Z`).toISOString();
    const endIso = new Date(`${newTaskEnd}T18:00:00Z`).toISOString();
    await ticketStore.createTicket({
      project_id: selectedProjectId,
      title: newTaskTitle.trim(),
      ticket_type: 'task',
      priority: newTaskPriority,
      start_date: startIso,
      due_date: endIso,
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

      <div role="group" aria-label="Échelle temporelle" style="display: flex; gap: 0.25rem;">
        {#each [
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
    <!-- Création rapide d'une tâche directement depuis le Gantt (REC-03) -->
    <form onsubmit={handleAddTaskFromGantt} class="rt-card" style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; padding: 0.75rem 1rem;">
      <strong>+ Tâche :</strong>
      <input class="uk-input uk-form-small" style="flex: 1; min-width: 190px;" type="text" placeholder="Ex: Configurer sauvegarde RustFS" bind:value={newTaskTitle} required />
      <input class="uk-input uk-form-small" style="width: auto;" type="date" bind:value={newTaskStart} required aria-label="Début nouvelle tâche" />
      <input class="uk-input uk-form-small" style="width: auto;" type="date" bind:value={newTaskEnd} required aria-label="Fin nouvelle tâche" />
      <select class="uk-select uk-form-small" style="width: auto;" bind:value={newTaskPriority} aria-label="Priorité nouvelle tâche">
        <option value="low">Basse</option>
        <option value="medium">Moyenne</option>
        <option value="high">Haute</option>
        <option value="critical">Critique</option>
      </select>
      <button class="uk-button uk-button-primary uk-button-small" type="submit">+ Ajouter tâche</button>
    </form>

    <!-- Création rapide d'un jalon -->
    <form onsubmit={handleAddMilestone} class="rt-card" style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; padding: 0.75rem 1rem;">
      <strong>◆ Ajouter un jalon :</strong>
      <input class="uk-input uk-form-small" style="flex: 1; min-width: 200px;" type="text" placeholder="Ex: Mise en production v1.0" bind:value={milestoneTitle} required />
      <input class="uk-input uk-form-small" style="width: auto;" type="date" bind:value={milestoneDate} required />
      <button class="uk-button uk-button-primary uk-button-small" type="submit">+ Jalon</button>
      <span style="margin-left: auto; font-size: 0.8rem; color: var(--rt-muted);">
        Légende : <span style="color: #e53e3e; font-weight: 700;">■ Chemin critique</span> · <span style="color: #ecc94b; font-weight: 700;">◆ Jalon</span>
      </span>
    </form>

    <!-- Grille Gantt -->
    <div class="rt-card" style="padding: 0; overflow-x: auto;">
      <div class="gantt-grid gantt-header">
        <div>Tâche</div>
        <div>Début</div>
        <div>Fin</div>
        <div>%</div>
        <div class="gantt-timeline-header">
          {#each headerTicks as tick}
            <span class="gantt-tick" style="left: {tick.leftPct}%;">{tick.label}</span>
          {/each}
        </div>
      </div>

      {#if schedule.tasks.length === 0}
        <p style="padding: 1.5rem; margin: 0; color: var(--rt-muted);">
          Aucune tâche dans ce projet. Créez des tickets dans <a href="/kanban">Kanban</a> ou ajoutez un jalon ci-dessus.
        </p>
      {:else}
        {#each schedule.tasks as task (task.id)}
          {@const geo = barGeometry(task)}
          {@const isCritical = criticalSet.has(task.id)}
          <div class="gantt-grid gantt-row">
            <div style="display: flex; align-items: center; gap: 0.4rem; min-width: 0;">
              <code>{task.code}</code>
              <span style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap;" title={task.title}>
                {task.is_milestone ? '◆ ' : ''}{task.title}
              </span>
            </div>

            <div>
              <input
                class="uk-input uk-form-small"
                type="date"
                value={toDateInput(task.start_date)}
                onchange={(e) => {
                  const val = (e.currentTarget as HTMLInputElement).value;
                  if (val) void updateTaskField(task, { start_date: new Date(`${val}T09:00:00Z`).toISOString() });
                }}
                aria-label="Date début {task.code}"
              />
            </div>

            <div>
              <input
                class="uk-input uk-form-small"
                type="date"
                value={toDateInput(task.due_date)}
                onchange={(e) => {
                  const val = (e.currentTarget as HTMLInputElement).value;
                  if (val) void updateTaskField(task, { due_date: new Date(`${val}T18:00:00Z`).toISOString() });
                }}
                aria-label="Date fin {task.code}"
              />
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
              {#if task.is_milestone}
                <div
                  class="gantt-milestone"
                  class:critical={isCritical}
                  style="left: {geo.leftPct}%;"
                  title="Jalon : {task.title}"
                ></div>
              {:else}
                <div
                  class="gantt-bar"
                  class:critical={isCritical}
                  style="left: {geo.leftPct}%; width: {geo.widthPct}%;"
                  title="{task.code} — {task.title} ({task.progress_percent}%)"
                >
                  <div class="gantt-bar-progress" style="width: {task.progress_percent}%;"></div>
                </div>
              {/if}
            </div>
          </div>
        {/each}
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
    grid-template-columns: 230px 135px 135px 68px minmax(360px, 1fr);
    gap: 0.5rem;
    align-items: center;
    padding: 0.55rem 0.85rem;
    border-bottom: 1px solid var(--rt-border);
  }

  .gantt-header {
    background: var(--rt-surface-alt);
    font-weight: 600;
    font-size: 0.82rem;
    color: var(--rt-muted);
  }

  .gantt-timeline-header {
    position: relative;
    height: 1.4rem;
  }

  .gantt-tick {
    position: absolute;
    top: 0;
    font-size: 0.72rem;
    white-space: nowrap;
  }

  .gantt-track {
    position: relative;
    height: 26px;
    background: var(--rt-bg);
    border: 1px solid var(--rt-border);
    border-radius: 6px;
    overflow: hidden;
  }

  .gantt-bar {
    position: absolute;
    top: 4px;
    height: 16px;
    background: color-mix(in srgb, var(--rt-accent) 35%, transparent);
    border: 1px solid var(--rt-accent);
    border-radius: 4px;
    overflow: hidden;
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
    top: 5px;
    width: 14px;
    height: 14px;
    background: #ecc94b;
    border: 2px solid #975a16;
    transform: rotate(45deg);
  }

  .gantt-milestone.critical {
    border-color: #e53e3e;
  }
</style>
