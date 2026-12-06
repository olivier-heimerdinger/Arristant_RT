<script lang="ts">
  import { onMount } from 'svelte';
  import { exportAsMarkdown } from '$lib/editor/export';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import {
    createTransportClient,
    type Project,
    type SystemHealth,
    type Ticket,
    type TimeCategory,
    type TimeEntry
  } from '$lib/transport/client';

  const client = createTransportClient();
  const ticketStore = new TicketsRepositoryFacade(client);

  let health = $state<SystemHealth | null>(null);
  let projects = $state<Project[]>([]);
  let allTickets = $state<Ticket[]>([]);
  let allTimeEntries = $state<TimeEntry[]>([]);
  let loading = $state(true);
  let errorMsg = $state<string | null>(null);

  let newKey = $state('');
  let newName = $state('');
  let newDescription = $state('');
  let creating = $state(false);

  let openTickets = $derived(allTickets.filter((t) => t.progress_percent < 100));
  let urgentTickets = $derived(
    openTickets.filter((t) => t.priority === 'critical' || t.priority === 'high')
  );
  let overdueTickets = $derived(
    openTickets.filter((t) => t.due_date && new Date(t.due_date).getTime() < Date.now())
  );
  let upcomingMilestones = $derived(
    allTickets.filter((t) => t.is_milestone && t.progress_percent < 100)
  );

  let timeByCategory = $derived.by(() => {
    const totals: Record<TimeCategory, number> = {
      dev: 0,
      support: 0,
      architecture: 0,
      meeting: 0,
      doc: 0
    };
    for (const e of allTimeEntries) {
      totals[e.category] = (totals[e.category] ?? 0) + e.duration_minutes;
    }
    return totals;
  });

  let totalMinutes = $derived(
    Object.values(timeByCategory).reduce((acc, v) => acc + v, 0)
  );

  function formatDuration(mins: number): string {
    const h = Math.floor(mins / 60);
    const m = mins % 60;
    return h > 0 ? `${h}h ${m.toString().padStart(2, '0')}m` : `${m} min`;
  }

  async function refresh() {
    loading = true;
    errorMsg = null;
    try {
      const [h, p] = await Promise.all([client.getHealth(), client.listProjects()]);
      health = h;
      projects = p;
    } catch (err) {
      errorMsg =
        err instanceof Error
          ? err.message
          : 'Impossible de joindre le backend Assistant R.T.';
      projects = await ticketStore.listProjects();
    }

    // Agrégation des tickets et des temps sur tous les projets actifs
    const ticketsAccum: Ticket[] = [];
    const timeAccum: TimeEntry[] = [];
    for (const proj of projects) {
      const pTickets = await ticketStore.listTickets(proj.id);
      ticketsAccum.push(...pTickets);
      for (const t of pTickets) {
        const entries = await ticketStore.listTimeEntries(t.id);
        timeAccum.push(...entries);
      }
    }
    allTickets = ticketsAccum;
    allTimeEntries = timeAccum;
    loading = false;
  }

  async function handleCreateProject(event: SubmitEvent) {
    event.preventDefault();
    if (!newKey.trim() || !newName.trim()) return;

    creating = true;
    errorMsg = null;
    try {
      const created = await client.createProject({
        key: newKey.trim(),
        name: newName.trim(),
        description: newDescription.trim() || null
      });
      projects = [created, ...projects];
      newKey = '';
      newName = '';
      newDescription = '';
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur lors de la création du projet.';
    } finally {
      creating = false;
    }
  }

  async function handleDeleteProject(id: string) {
    try {
      await client.deleteProject(id);
      projects = projects.filter((p) => p.id !== id);
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur lors de la suppression.';
    }
  }

  function exportTimeReportMd() {
    const today = new Date().toLocaleDateString('fr-FR');
    const md = [
      `# Rapport R.T. — Synthèse & Temps Passés (${today})`,
      '',
      '## Indicateurs Globaux',
      `- **Projets actifs** : ${projects.length}`,
      `- **Tickets ouverts** : ${openTickets.length} (dont ${urgentTickets.length} urgents / critiques)`,
      `- **Tâches en retard** : ${overdueTickets.length}`,
      `- **Jalons à venir** : ${upcomingMilestones.length}`,
      '',
      '## Répartition des Temps',
      `- **Développement** : ${formatDuration(timeByCategory.dev)}`,
      `- **Support** : ${formatDuration(timeByCategory.support)}`,
      `- **Architecture** : ${formatDuration(timeByCategory.architecture)}`,
      `- **Réunions** : ${formatDuration(timeByCategory.meeting)}`,
      `- **Documentation** : ${formatDuration(timeByCategory.doc)}`,
      `- **TOTAL** : **${formatDuration(totalMinutes)}**`
    ].join('\n');
    exportAsMarkdown(`rapport-rt-${new Date().toISOString().slice(0, 10)}`, md);
  }

  function exportTimeReportCsv() {
    const header = 'date,categorie,duree_minutes,note';
    const rows = allTimeEntries.map((e) => {
      const note = (e.note ?? '').replace(/"/g, '""');
      return `${e.logged_at},${e.category},${e.duration_minutes},"${note}"`;
    });
    const csv = [header, ...rows].join('\n');
    const blob = new Blob([csv], { type: 'text/csv;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `temps-rt-${new Date().toISOString().slice(0, 10)}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }

  onMount(() => {
    void refresh();
  });
</script>

<section style="display: flex; flex-direction: column; gap: 1.35rem; max-width: 1120px;">
  <header style="display: flex; justify-content: space-between; align-items: center; gap: 1rem;">
    <div>
      <h1 style="margin: 0; font-size: 1.6rem;">Tableau de bord — Responsable Technique</h1>
      <p style="margin: 0.25rem 0 0; color: var(--rt-muted);">
        Transport actif : <code>{client.mode}</code>
      </p>
    </div>
    <button class="uk-button uk-button-default uk-button-small" onclick={refresh} disabled={loading}>
      Actualiser
    </button>
  </header>

  {#if errorMsg}
    <div class="uk-alert-warning" style="padding: 1rem; border-radius: 8px;" role="alert">
      <strong>Backend non connecté :</strong> {errorMsg}
      <div style="font-size: 0.85rem; margin-top: 0.35rem;">
        Lancez <code>apps/server</code> (ou la stack Podman <code>infra/compose.yml</code>) ou utilisez l'exécutable Desktop Tauri 2.
      </div>
    </div>
  {/if}

  <!-- KPIs consolidés R.T. -->
  <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(175px, 1fr)); gap: 0.85rem;">
    <div class="rt-card">
      <div style="font-size: 0.8rem; color: var(--rt-muted);">Projets actifs</div>
      <div style="font-size: 1.75rem; font-weight: 700;">{projects.length}</div>
    </div>
    <div class="rt-card">
      <div style="font-size: 0.8rem; color: var(--rt-muted);">Tickets ouverts</div>
      <div style="font-size: 1.75rem; font-weight: 700;">{openTickets.length}</div>
    </div>
    <div class="rt-card">
      <div style="font-size: 0.8rem; color: var(--rt-muted);">Priorité Haute / Critique</div>
      <div style="font-size: 1.75rem; font-weight: 700; color: #dd6b20;">{urgentTickets.length}</div>
    </div>
    <div class="rt-card">
      <div style="font-size: 0.8rem; color: var(--rt-muted);">Tâches en retard</div>
      <div style="font-size: 1.75rem; font-weight: 700; color: #e53e3e;">{overdueTickets.length}</div>
    </div>
    <div class="rt-card">
      <div style="font-size: 0.8rem; color: var(--rt-muted);">Jalons à venir</div>
      <div style="font-size: 1.75rem; font-weight: 700; color: #ecc94b;">{upcomingMilestones.length}</div>
    </div>
  </div>

  <!-- Rapports automatiques des temps Dev & Support -->
  <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.85rem;">
    <div style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.5rem;">
      <div>
        <h2 style="margin: 0; font-size: 1.1rem;">Rapport des Temps (Dev & Support)</h2>
        <span style="font-size: 0.82rem; color: var(--rt-muted);">
          Total enregistré : <strong>{formatDuration(totalMinutes)}</strong> ({allTimeEntries.length} saisies)
        </span>
      </div>
      <div style="display: flex; gap: 0.45rem;">
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={exportTimeReportMd}>
          Exporter Rapport .md
        </button>
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={exportTimeReportCsv}>
          Exporter CSV
        </button>
      </div>
    </div>

    <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 0.65rem;">
      <div><strong>Développement :</strong><br />{formatDuration(timeByCategory.dev)}</div>
      <div><strong>Support :</strong><br />{formatDuration(timeByCategory.support)}</div>
      <div><strong>Architecture :</strong><br />{formatDuration(timeByCategory.architecture)}</div>
      <div><strong>Réunions :</strong><br />{formatDuration(timeByCategory.meeting)}</div>
      <div><strong>Documentation :</strong><br />{formatDuration(timeByCategory.doc)}</div>
    </div>
  </div>

  <!-- État des services -->
  <div class="rt-card">
    <h2 style="margin-top: 0; font-size: 1.1rem;">État des Services (Architecture Duale)</h2>
    {#if health}
      <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 0.75rem;">
        <div><strong>Runtime :</strong><br /><code>{health.runtime}</code></div>
        <div><strong>Base de données :</strong><br /><code>{health.database_engine}</code></div>
        <div><strong>Recherche :</strong><br /><code>{health.search_engine}</code></div>
        <div><strong>Stockage :</strong><br /><code>{health.storage_backend}</code></div>
        <div><strong>Dictée (STT) :</strong><br /><code>{health.stt_provider}</code></div>
        <div><strong>Assistant IA :</strong><br /><code>{health.ai_provider}</code></div>
      </div>
    {:else if loading}
      <p style="color: var(--rt-muted); margin: 0;">Vérification des services en cours…</p>
    {:else}
      <p style="color: var(--rt-muted); margin: 0;">Aucun service détecté.</p>
    {/if}
  </div>

  <!-- Gestion des projets -->
  <div class="rt-card">
    <h2 style="margin-top: 0; font-size: 1.1rem;">Projets Techniques</h2>

    <form
      onsubmit={handleCreateProject}
      style="display: grid; grid-template-columns: 185px 1fr 1fr auto; gap: 0.75rem; margin-bottom: 1.25rem;"
    >
      <input
        class="uk-input"
        type="text"
        placeholder="Préfixe tickets (ex: INFRA)"
        title="Code court (2 à 10 caractères) utilisé comme préfixe pour numéroter les tickets (ex: INFRA-1)"
        maxlength="10"
        required
        bind:value={newKey}
        aria-label="Préfixe tickets du projet"
      />
      <input
        class="uk-input"
        type="text"
        placeholder="Nom du projet"
        required
        bind:value={newName}
        aria-label="Nom du projet"
      />
      <input
        class="uk-input"
        type="text"
        placeholder="Description (optionnelle)"
        bind:value={newDescription}
        aria-label="Description du projet"
      />
      <button class="uk-button uk-button-primary" type="submit" disabled={creating}>
        Ajouter
      </button>
    </form>

    {#if projects.length === 0}
      <p style="color: var(--rt-muted); margin: 0;">
        Aucun projet pour le moment. Créez votre premier projet technique ci-dessus.
      </p>
    {:else}
      <table class="uk-table uk-table-divider uk-table-small">
        <thead>
          <tr>
            <th>Préfixe</th>
            <th>Nom</th>
            <th>Description</th>
            <th style="text-align: right;">Actions</th>
          </tr>
        </thead>
        <tbody>
          {#each projects as project (project.id)}
            <tr>
              <td><code>{project.key}</code></td>
              <td><strong>{project.name}</strong></td>
              <td>{project.description ?? '—'}</td>
              <td style="text-align: right;">
                <button
                  class="uk-button uk-button-danger uk-button-small"
                  onclick={() => handleDeleteProject(project.id)}
                >
                  Archiver
                </button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
</section>
