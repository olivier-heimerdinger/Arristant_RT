<script lang="ts">
  import { onMount } from 'svelte';
  import {
    createTransportClient,
    type Project,
    type SystemHealth
  } from '$lib/transport/client';

  const client = createTransportClient();

  let health = $state<SystemHealth | null>(null);
  let projects = $state<Project[]>([]);
  let loading = $state(true);
  let errorMsg = $state<string | null>(null);

  let newKey = $state('');
  let newName = $state('');
  let newDescription = $state('');
  let creating = $state(false);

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
    } finally {
      loading = false;
    }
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

  onMount(() => {
    void refresh();
  });
</script>

<section style="display: flex; flex-direction: column; gap: 1.5rem; max-width: 1080px;">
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

  <div class="rt-card">
    <h2 style="margin-top: 0; font-size: 1.1rem;">Projets Techniques</h2>

    <form
      onsubmit={handleCreateProject}
      style="display: grid; grid-template-columns: 120px 1fr 1fr auto; gap: 0.75rem; margin-bottom: 1.25rem;"
    >
      <input
        class="uk-input"
        type="text"
        placeholder="Clé (INFRA)"
        maxlength="10"
        required
        bind:value={newKey}
        aria-label="Clé du projet"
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
            <th>Clé</th>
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
