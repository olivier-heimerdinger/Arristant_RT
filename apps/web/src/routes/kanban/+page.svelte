<script lang="ts">
  import { onMount } from 'svelte';
  import HybridEditor from '$lib/components/HybridEditor.svelte';
  import { exportProjectAsPdf, exportTicketAsPdf } from '$lib/editor/export';
  import { FoldersRepositoryFacade, flattenFolderTree } from '$lib/folders/store';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import { TICKET_TEMPLATES } from '$lib/tickets/templates';
  import {
    computeTicketTimeStats,
    formatMinutes,
    fromDateTimeLocalInput,
    parseDurationToMinutes,
    toDateTimeLocalInput
  } from '$lib/tickets/time';
  import type {
    Folder,
    KanbanColumn,
    Priority,
    Project,
    Ticket,
    TicketType,
    TimeCategory,
    TimeEntry
  } from '$lib/transport/client';

  const store = new TicketsRepositoryFacade();
  const folderStore = new FoldersRepositoryFacade();

  let projects = $state<Project[]>([]);
  let folders = $state<Folder[]>([]);
  let folderTree = $derived(flattenFolderTree(folders));
  let selectedProjectId = $state<string | null>(null);
  let columns = $state<KanbanColumn[]>([]);
  let tickets = $state<Ticket[]>([]);
  let archivedTickets = $state<Ticket[]>([]);
  let showArchived = $state(false);
  let backendMode = $state<'rust-backend' | 'browser-local'>('rust-backend');

  // Filtres
  let filterSearch = $state('');
  let filterPriority = $state<Priority | 'all'>('all');
  let filterType = $state<TicketType | 'all'>('all');

  // Drag & Drop
  let draggedTicketId = $state<string | null>(null);
  let dropTargetColId = $state<string | null>(null);

  // Création rapide
  let showCreator = $state(false);
  let newTitle = $state('');
  let newType = $state<TicketType>('task');
  let newPriority = $state<Priority>('medium');
  let newColumnId = $state<string | null>(null);
  let newDescription = $state('');
  let newEstimated = $state<number | null>(null);

  // Détail / Édition & Temps passés
  let activeTicketId = $state<string | null>(null);
  let activeTimeEntries = $state<TimeEntry[]>([]);
  let timeEntriesByTicket = $state<Record<string, TimeEntry[]>>({});
  let logDuration = $state('30m');
  let logCategory = $state<TimeCategory>('dev');
  let logNote = $state('');

  // Nouvelle colonne
  let newColName = $state('');

  let activeTicket = $derived(tickets.find((t) => t.id === activeTicketId) ?? null);

  let filteredTickets = $derived(
    tickets.filter((t) => {
      if (filterPriority !== 'all' && t.priority !== filterPriority) return false;
      if (filterType !== 'all' && t.ticket_type !== filterType) return false;
      if (filterSearch.trim()) {
        const q = filterSearch.toLowerCase();
        return (
          t.title.toLowerCase().includes(q) ||
          t.code.toLowerCase().includes(q) ||
          t.description_md.toLowerCase().includes(q)
        );
      }
      return true;
    })
  );

  function ticketsInColumn(colId: string): Ticket[] {
    return filteredTickets.filter((t) => t.column_id === colId);
  }

  async function loadProjects() {
    const [loadedProjects, loadedFolders] = await Promise.all([
      store.listProjects(),
      folderStore.listFolders()
    ]);
    projects = loadedProjects;
    folders = loadedFolders;
    backendMode = store.backendMode;

    const params = typeof window !== 'undefined' ? new URLSearchParams(window.location.search) : null;
    const reqProject = params?.get('project');
    const reqTicket = params?.get('ticket');

    const initialProject =
      (reqProject && projects.find((p) => p.id === reqProject)?.id) ||
      (!selectedProjectId && projects.length > 0 ? projects[0].id : selectedProjectId);

    if (initialProject) {
      await selectProject(initialProject);
      if (reqTicket) {
        const target = tickets.find((t) => t.id === reqTicket);
        if (target) await openTicket(target);
      }
    }
  }

  async function selectProject(projectId: string) {
    selectedProjectId = projectId;
    activeTicketId = null;
    const [cols, items, archived] = await Promise.all([
      store.listColumns(projectId),
      store.listTickets(projectId),
      store.listArchivedTickets(projectId)
    ]);
    columns = cols;
    tickets = items;
    archivedTickets = archived;
    newColumnId = cols[0]?.id ?? null;

    const entriesPairs = await Promise.all(
      items.map(async (t) => [t.id, await store.listTimeEntries(t.id).catch(() => [] as TimeEntry[])] as const)
    );
    timeEntriesByTicket = Object.fromEntries(entriesPairs);
  }

  function applyTemplate(templateId: string) {
    const tpl = TICKET_TEMPLATES.find((t) => t.id === templateId);
    if (!tpl) return;
    newType = tpl.ticket_type;
    newPriority = tpl.default_priority;
    newDescription = tpl.body_md;
  }

  async function handleCreateTicket(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedProjectId || !newTitle.trim()) return;
    const created = await store.createTicket({
      project_id: selectedProjectId,
      title: newTitle.trim(),
      description_md: newDescription,
      ticket_type: newType,
      priority: newPriority,
      column_id: newColumnId,
      estimated_minutes: newEstimated
    });
    tickets = [created, ...tickets];
    newTitle = '';
    newDescription = '';
    newEstimated = null;
    showCreator = false;
  }

  async function handleDrop(targetColId: string) {
    dropTargetColId = null;
    if (!draggedTicketId) return;
    const ticket = tickets.find((t) => t.id === draggedTicketId);
    draggedTicketId = null;
    if (!ticket || ticket.column_id === targetColId) return;

    const targetCol = columns.find((c) => c.id === targetColId);
    const nextProgress = targetCol?.status_category === 'done' ? 100 : ticket.progress_percent;

    const updated = await store.updateTicket(ticket.id, {
      column_id: targetColId,
      progress_percent: nextProgress
    });
    tickets = tickets.map((t) => (t.id === updated.id ? updated : t));
  }

  async function openTicket(ticket: Ticket) {
    activeTicketId = ticket.id;
    activeTimeEntries = await store.listTimeEntries(ticket.id);
  }

  async function handleUpdateActive(patch: Parameters<typeof store.updateTicket>[1]) {
    if (!activeTicket) return;
    const updated = await store.updateTicket(activeTicket.id, patch);
    tickets = tickets.map((t) => (t.id === updated.id ? updated : t));
  }

  async function handleArchiveActive() {
    if (!activeTicket) return;
    const archived = { ...activeTicket, deleted_at: new Date().toISOString() };
    await store.deleteTicket(activeTicket.id);
    tickets = tickets.filter((t) => t.id !== activeTicket.id);
    archivedTickets = [archived, ...archivedTickets];
    activeTicketId = null;
  }

  async function handleRestoreTicket(ticket: Ticket) {
    await store.restoreTicket(ticket.id);
    archivedTickets = archivedTickets.filter((t) => t.id !== ticket.id);
    tickets = [{ ...ticket, deleted_at: null }, ...tickets];
  }

  async function handleLogTime(e: SubmitEvent) {
    e.preventDefault();
    const mins = parseDurationToMinutes(logDuration);
    if (!activeTicket || !mins || mins <= 0) return;
    const entry = await store.logTime({
      ticket_id: activeTicket.id,
      category: logCategory,
      duration_minutes: mins,
      note: logNote.trim() || null
    });
    activeTimeEntries = [entry, ...activeTimeEntries];
    timeEntriesByTicket = {
      ...timeEntriesByTicket,
      [activeTicket.id]: activeTimeEntries
    };
    logNote = '';
  }

  async function handleAddColumn(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedProjectId || !newColName.trim()) return;
    const col = await store.createColumn({
      project_id: selectedProjectId,
      name: newColName.trim()
    });
    columns = [...columns, col];
    newColName = '';
  }

  function priorityColor(p: Priority): string {
    switch (p) {
      case 'critical':
        return '#e53e3e';
      case 'high':
        return '#dd6b20';
      case 'medium':
        return '#3182ce';
      case 'low':
        return '#718096';
    }
  }

  onMount(() => {
    void loadProjects();
  });
</script>

<section style="display: flex; flex-direction: column; gap: 1rem;">
  <header style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;">
    <div style="display: flex; align-items: center; gap: 0.75rem;">
      <h1 style="margin: 0; font-size: 1.5rem;">Tickets & Kanban</h1>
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

      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        disabled={!selectedProjectId}
        onclick={() => {
          const cur = projects.find((p) => p.id === selectedProjectId);
          if (cur) exportProjectAsPdf(cur, tickets);
        }}
        title="Exporter la synthèse complète du projet et ses tickets en PDF"
      >
        PDF Projet
      </button>

      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        disabled={!selectedProjectId}
        onclick={() => (showArchived = !showArchived)}
      >
        Archives ({archivedTickets.length})
      </button>

      <button
        type="button"
        class="uk-button uk-button-primary uk-button-small"
        disabled={!selectedProjectId}
        onclick={() => (showCreator = !showCreator)}
      >
        {showCreator ? 'Fermer' : '+ Nouveau Ticket'}
      </button>
    </div>
  </header>

  {#if projects.length === 0}
    <div class="rt-card">
      <p style="margin: 0; color: var(--rt-muted);">
        Créez d'abord un projet technique dans le <a href="/">Tableau de bord R.T.</a> pour utiliser le Kanban.
      </p>
    </div>
  {:else}
    <!-- Barre de filtres -->
    <div class="rt-card" style="display: flex; flex-wrap: wrap; gap: 0.6rem; align-items: center; padding: 0.75rem 1rem;">
      <input
        class="uk-input uk-form-small"
        style="max-width: 240px;"
        type="search"
        placeholder="Filtrer (code, titre, contenu)…"
        bind:value={filterSearch}
      />
      <select class="uk-select uk-form-small" style="width: auto;" bind:value={filterPriority} aria-label="Filtrer par priorité">
        <option value="all">Toutes priorités</option>
        <option value="critical">Critique</option>
        <option value="high">Haute</option>
        <option value="medium">Moyenne</option>
        <option value="low">Basse</option>
      </select>
      <select class="uk-select uk-form-small" style="width: auto;" bind:value={filterType} aria-label="Filtrer par type">
        <option value="all">Tous types</option>
        <option value="feature">Feature</option>
        <option value="bug">Bug</option>
        <option value="support">Support</option>
        <option value="tech_debt">Dette Tech</option>
        <option value="task">Tâche</option>
        <option value="milestone">Jalon</option>
      </select>

      <form onsubmit={handleAddColumn} style="display: flex; gap: 0.35rem; margin-left: auto;">
        <input
          class="uk-input uk-form-small"
          style="width: 165px;"
          type="text"
          placeholder="+ Nouvelle colonne"
          bind:value={newColName}
        />
        <button class="uk-button uk-button-default uk-button-small" type="submit">+</button>
      </form>
    </div>

    <!-- Panneau de création rapide avec templates & éditeur hybride -->
    {#if showCreator}
      <form onsubmit={handleCreateTicket} class="rt-card" style="display: flex; flex-direction: column; gap: 0.85rem;">
        <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;">
          <strong>Modèles rapides :</strong>
          {#each TICKET_TEMPLATES as tpl (tpl.id)}
            <button
              type="button"
              class="uk-button uk-button-default uk-button-small"
              onclick={() => applyTemplate(tpl.id)}
            >
              {tpl.label}
            </button>
          {/each}
        </div>

        <div style="display: grid; grid-template-columns: 2fr 1fr 1fr 1fr 120px; gap: 0.6rem;">
          <input class="uk-input uk-form-small" type="text" required placeholder="Titre du ticket" bind:value={newTitle} />
          <select class="uk-select uk-form-small" bind:value={newType}>
            <option value="task">Tâche</option>
            <option value="feature">Feature</option>
            <option value="bug">Bug</option>
            <option value="support">Support</option>
            <option value="tech_debt">Dette Tech</option>
            <option value="milestone">Jalon</option>
          </select>
          <select class="uk-select uk-form-small" bind:value={newPriority}>
            <option value="low">Basse</option>
            <option value="medium">Moyenne</option>
            <option value="high">Haute</option>
            <option value="critical">Critique</option>
          </select>
          <select class="uk-select uk-form-small" bind:value={newColumnId}>
            {#each columns as col (col.id)}
              <option value={col.id}>{col.name}</option>
            {/each}
          </select>
          <input
            class="uk-input uk-form-small"
            type="number"
            min="0"
            placeholder="Estim. (min)"
            bind:value={newEstimated}
          />
        </div>

        <HybridEditor value={newDescription} onchange={(v) => (newDescription = v)} />

        <div style="display: flex; justify-content: flex-end; gap: 0.5rem;">
          <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (showCreator = false)}>
            Annuler
          </button>
          <button type="submit" class="uk-button uk-button-primary uk-button-small">
            Créer le ticket
          </button>
        </div>
      </form>
    {/if}

    <!-- Panneau des tickets archivés (REC-01) -->
    {#if showArchived}
      <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.65rem;">
        <div style="display: flex; justify-content: space-between; align-items: center;">
          <h2 style="margin: 0; font-size: 1rem;">Tickets archivés ({archivedTickets.length})</h2>
          <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (showArchived = false)}>
            Fermer
          </button>
        </div>
        {#if archivedTickets.length === 0}
          <p style="margin: 0; font-size: 0.88rem; color: var(--rt-muted);">Aucun ticket archivé dans ce projet.</p>
        {:else}
          <ul class="uk-list uk-list-divider" style="margin: 0; font-size: 0.9rem;">
            {#each archivedTickets as arch (arch.id)}
              <li style="display: flex; justify-content: space-between; align-items: center; gap: 0.6rem;">
                <div>
                  <code>{arch.code}</code>
                  <span class="rt-badge-soon" style="margin: 0 0.4rem;">Archivé</span>
                  <strong>{arch.title}</strong>
                </div>
                <button
                  type="button"
                  class="uk-button uk-button-primary uk-button-small"
                  onclick={() => handleRestoreTicket(arch)}
                >
                  Restaurer
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}

    <!-- Tableau Kanban -->
    <div class="kanban-board">
      {#each columns as col (col.id)}
        {@const colTickets = ticketsInColumn(col.id)}
        {@const overWip = col.wip_limit !== null && colTickets.length > col.wip_limit}
        <div
          class="kanban-col"
          class:drop-active={dropTargetColId === col.id}
          role="region"
          aria-label="Colonne {col.name}"
          ondragover={(e) => {
            e.preventDefault();
            dropTargetColId = col.id;
          }}
          ondragleave={() => {
            if (dropTargetColId === col.id) dropTargetColId = null;
          }}
          ondrop={(e) => {
            e.preventDefault();
            void handleDrop(col.id);
          }}
        >
          <div class="kanban-col-header">
            <strong>{col.name}</strong>
            <span class="rt-badge-soon" class:wip-alert={overWip}>
              {colTickets.length}{col.wip_limit ? ` / ${col.wip_limit}` : ''}
            </span>
          </div>

          <div class="kanban-cards">
            {#each colTickets as ticket (ticket.id)}
              <button
                type="button"
                class="kanban-card"
                draggable="true"
                ondragstart={() => (draggedTicketId = ticket.id)}
                onclick={() => openTicket(ticket)}
              >
                <div style="display: flex; justify-content: space-between; align-items: center; gap: 0.4rem;">
                  <code>{ticket.code}</code>
                  <span class="prio-dot" style="background: {priorityColor(ticket.priority)};" title="Priorité : {ticket.priority}"></span>
                </div>
                <div style="font-weight: 600; margin-top: 0.35rem; text-align: left;">
                  {ticket.title}
                </div>
                <div style="display: flex; justify-content: space-between; margin-top: 0.45rem; font-size: 0.75rem; color: var(--rt-muted);">
                  <span>{ticket.ticket_type}</span>
                  <span>{ticket.progress_percent}%</span>
                </div>
                {#if ticket.estimated_minutes || (timeEntriesByTicket[ticket.id]?.length ?? 0) > 0 || ticket.remaining_minutes !== null}
                  {@const st = computeTicketTimeStats(ticket, timeEntriesByTicket[ticket.id] ?? [])}
                  <div style="display: flex; flex-wrap: wrap; gap: 0.35rem; margin-top: 0.35rem; font-size: 0.71rem; color: var(--rt-muted);">
                    <span>Est. <strong>{formatMinutes(st.estimatedMinutes)}</strong></span>
                    <span>Passé <strong>{formatMinutes(st.loggedMinutes)}</strong></span>
                    <span style="color: {st.overrunMinutes > 0 ? '#f0506e' : 'inherit'};">
                      RAF <strong>{formatMinutes(st.rafMinutes)}</strong>
                    </span>
                  </div>
                {/if}
              </button>
            {/each}
          </div>
        </div>
      {/each}
    </div>

    <!-- Panneau détail & suivi de temps du ticket sélectionné -->
    {#if activeTicket}
      <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.9rem;">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 0.75rem;">
          <div style="display: flex; align-items: center; gap: 0.6rem; flex: 1;">
            <code>{activeTicket.code}</code>
            <input
              class="uk-input uk-form-small"
              type="text"
              value={activeTicket.title}
              onchange={(e) => handleUpdateActive({ title: (e.currentTarget as HTMLInputElement).value })}
              style="font-weight: 700;"
            />
          </div>
          <div style="display: flex; gap: 0.4rem;">
            <button
              type="button"
              class="uk-button uk-button-default uk-button-small"
              onclick={() => exportTicketAsPdf(activeTicket, activeTimeEntries)}
              title="Générer la fiche PDF de ce ticket"
            >
              Exporter PDF
            </button>
            <button type="button" class="uk-button uk-button-danger uk-button-small" onclick={handleArchiveActive}>
              Archiver
            </button>
            <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (activeTicketId = null)}>
              Fermer
            </button>
          </div>
        </div>

        <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 0.6rem;">
          <label style="font-size: 0.8rem;">
            Colonne
            <select
              class="uk-select uk-form-small"
              value={activeTicket.column_id}
              onchange={(e) => handleUpdateActive({ column_id: (e.currentTarget as HTMLSelectElement).value })}
            >
              {#each columns as col (col.id)}
                <option value={col.id}>{col.name}</option>
              {/each}
            </select>
          </label>
          <label style="font-size: 0.8rem;">
            Priorité
            <select
              class="uk-select uk-form-small"
              value={activeTicket.priority}
              onchange={(e) => handleUpdateActive({ priority: (e.currentTarget as HTMLSelectElement).value as Priority })}
            >
              <option value="low">Basse</option>
              <option value="medium">Moyenne</option>
              <option value="high">Haute</option>
              <option value="critical">Critique</option>
            </select>
          </label>
          <label style="font-size: 0.8rem;">
            Dossier
            <select
              class="uk-select uk-form-small"
              value={activeTicket.folder_id ?? ''}
              onchange={(e) => {
                const v = (e.currentTarget as HTMLSelectElement).value;
                handleUpdateActive({ folder_id: v === '' ? null : v });
              }}
            >
              <option value="">Sans dossier (racine)</option>
              {#each folderTree as node (node.folder.id)}
                <option value={node.folder.id}>{node.pathLabel}</option>
              {/each}
            </select>
          </label>
          <label style="font-size: 0.8rem;">
            Avancement ({activeTicket.progress_percent}%)
            <input
              type="range"
              min="0"
              max="100"
              step="5"
              value={activeTicket.progress_percent}
              onchange={(e) => handleUpdateActive({ progress_percent: Number((e.currentTarget as HTMLInputElement).value) })}
              style="width: 100%;"
            />
          </label>
        </div>

        <!-- Planification horaire & Suivi de charge (Estimé / Passé / RAF) -->
        {#if activeTicket}
          {@const activeStats = computeTicketTimeStats(activeTicket, activeTimeEntries)}
          <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 0.6rem; padding: 0.65rem; background: var(--rt-surface-alt); border: 1px solid var(--rt-border); border-radius: 8px;">
            <label style="font-size: 0.8rem;">
              Début (date/heure)
              <input
                class="uk-input uk-form-small"
                type="datetime-local"
                value={toDateTimeLocalInput(activeTicket.start_date)}
                onchange={(e) => {
                  const iso = fromDateTimeLocalInput((e.currentTarget as HTMLInputElement).value);
                  if (iso) void handleUpdateActive({ start_date: iso });
                }}
              />
            </label>
            <label style="font-size: 0.8rem;">
              Fin (date/heure)
              <input
                class="uk-input uk-form-small"
                type="datetime-local"
                value={toDateTimeLocalInput(activeTicket.due_date)}
                onchange={(e) => {
                  const iso = fromDateTimeLocalInput((e.currentTarget as HTMLInputElement).value);
                  if (iso) void handleUpdateActive({ due_date: iso });
                }}
              />
            </label>
            <label style="font-size: 0.8rem;">
              Temps estimé (ex: 4h, 2h30)
              <input
                class="uk-input uk-form-small"
                type="text"
                value={activeStats.estimatedMinutes > 0 ? formatMinutes(activeStats.estimatedMinutes) : ''}
                placeholder="0h"
                onchange={(e) => {
                  const mins = parseDurationToMinutes((e.currentTarget as HTMLInputElement).value);
                  if (mins !== null) void handleUpdateActive({ estimated_minutes: mins });
                }}
              />
            </label>
            <div style="font-size: 0.8rem; display: flex; flex-direction: column; justify-content: center;">
              <span style="color: var(--rt-muted);">Temps passé cumulé</span>
              <strong style="font-size: 1rem;">{formatMinutes(activeStats.loggedMinutes)}</strong>
            </div>
            <label style="font-size: 0.8rem;">
              RAF — Reste À Faire
              {#if activeStats.isRafManual}
                <button
                  type="button"
                  style="margin-left: 0.3rem; font-size: 0.7rem; background: none; border: none; color: var(--rt-accent); cursor: pointer; padding: 0;"
                  onclick={() => void handleUpdateActive({ remaining_minutes: null })}
                >
                  (Auto)
                </button>
              {/if}
              <input
                class="uk-input uk-form-small"
                type="text"
                value={formatMinutes(activeStats.rafMinutes)}
                onchange={(e) => {
                  const raw = (e.currentTarget as HTMLInputElement).value.trim();
                  if (!raw) {
                    void handleUpdateActive({ remaining_minutes: null });
                    return;
                  }
                  const mins = parseDurationToMinutes(raw);
                  if (mins !== null) void handleUpdateActive({ remaining_minutes: mins });
                }}
                style={activeStats.overrunMinutes > 0 ? 'border-color: #f0506e;' : ''}
              />
              {#if activeStats.overrunMinutes > 0}
                <span style="font-size: 0.72rem; color: #f0506e;">
                  Dépassement : +{formatMinutes(activeStats.overrunMinutes)}
                </span>
              {/if}
            </label>
          </div>
        {/if}

        <HybridEditor
          value={activeTicket.description_md}
          onchange={(next) => handleUpdateActive({ description_md: next })}
        />

        <!-- Suivi des temps passés -->
        <div style="border-top: 1px solid var(--rt-border); padding-top: 0.75rem;">
          <h3 style="margin: 0 0 0.5rem; font-size: 0.95rem;">Temps passés (Dev / Support / Architecture)</h3>
          <form onsubmit={handleLogTime} style="display: flex; flex-wrap: wrap; gap: 0.5rem; margin-bottom: 0.6rem;">
            <select class="uk-select uk-form-small" style="width: auto;" bind:value={logCategory}>
              <option value="dev">Développement</option>
              <option value="support">Support</option>
              <option value="architecture">Architecture</option>
              <option value="meeting">Réunion</option>
              <option value="doc">Documentation</option>
            </select>
            <input class="uk-input uk-form-small" style="width: 110px;" type="text" placeholder="Ex: 1h30, 45m" bind:value={logDuration} required />
            <input class="uk-input uk-form-small" style="flex: 1; min-width: 180px;" type="text" placeholder="Note optionnelle..." bind:value={logNote} />
            <button class="uk-button uk-button-primary uk-button-small" type="submit">+ Enregistrer</button>
          </form>

          {#if activeTimeEntries.length > 0}
            <ul class="uk-list uk-list-divider" style="margin: 0; font-size: 0.85rem;">
              {#each activeTimeEntries as entry (entry.id)}
                <li>
                  <strong>{formatMinutes(entry.duration_minutes)}</strong> ({entry.category}) — {entry.note ?? 'Sans note'}
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </div>
    {/if}
  {/if}
</section>

<style>
  .kanban-board {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 0.85rem;
    align-items: start;
  }

  .kanban-col {
    background: var(--rt-surface-alt);
    border: 1px solid var(--rt-border);
    border-radius: 10px;
    padding: 0.75rem;
    min-height: 360px;
    display: flex;
    flex-direction: column;
    gap: 0.65rem;
  }

  .kanban-col.drop-active {
    border-color: var(--rt-accent);
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--rt-accent) 30%, transparent);
  }

  .kanban-col-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .wip-alert {
    border-color: #e53e3e;
    color: #e53e3e;
    font-weight: 700;
  }

  .kanban-cards {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
  }

  .kanban-card {
    background: var(--rt-surface);
    border: 1px solid var(--rt-border);
    border-radius: 8px;
    padding: 0.65rem 0.75rem;
    color: var(--rt-text);
    cursor: grab;
    width: 100%;
    transition: border-color 0.15s ease;
  }

  .kanban-card:hover {
    border-color: var(--rt-accent);
  }

  .prio-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
  }
</style>
