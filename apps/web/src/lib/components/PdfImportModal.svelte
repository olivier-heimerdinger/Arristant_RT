<script lang="ts">
  import HybridEditor from '$lib/components/HybridEditor.svelte';
  import { extractTextFromPdfFile } from '$lib/pdf/importer';
  import type { Project } from '$lib/transport/client';

  interface Props {
    projects: Project[];
    activeFolderName?: string | null;
    onCreateDoc: (title: string, markdown: string) => Promise<void>;
    onCreateTicket: (projectId: string, title: string, markdown: string) => Promise<void>;
    onCreateProject: (key: string, name: string, description: string) => Promise<void>;
    onclose: () => void;
  }

  let {
    projects,
    activeFolderName = null,
    onCreateDoc,
    onCreateTicket,
    onCreateProject,
    onclose
  }: Props = $props();

  let fileInputEl = $state<HTMLInputElement | null>(null);
  let parsing = $state(false);
  let busy = $state(false);
  let errorMsg = $state('');
  let pageCount = $state(0);
  let title = $state('');
  let projectKey = $state('');
  let targetProjectId = $state<string>('');
  let markdown = $state('');

  $effect(() => {
    if (!targetProjectId && projects.length > 0) {
      targetProjectId = projects[0].id;
    }
  });

  async function handleFileSelect(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    parsing = true;
    errorMsg = '';
    try {
      const extracted = await extractTextFromPdfFile(file);
      title = extracted.title;
      projectKey = extracted.suggestedKey;
      pageCount = extracted.pageCount;
      markdown = extracted.markdown;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Impossible de lire ce fichier PDF.';
    } finally {
      parsing = false;
      input.value = '';
    }
  }

  async function runAction(fn: () => Promise<void>) {
    busy = true;
    errorMsg = '';
    try {
      await fn();
      onclose();
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur lors de la génération.';
    } finally {
      busy = false;
    }
  }
</script>

<div class="rt-card pdf-import-panel">
  <div style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.5rem;">
    <div>
      <h2 style="margin: 0; font-size: 1.05rem;">📥 Importer un PDF → Générer un Doc, un Ticket ou un Projet</h2>
      <p style="margin: 0.15rem 0 0; font-size: 0.82rem; color: var(--rt-muted);">
        Choisissez un fichier <code>.pdf</code> : son texte est extrait localement en Markdown éditable, puis converti en 1 clic.
        {#if activeFolderName}
          (Sera rangé dans le dossier <strong>{activeFolderName}</strong>.)
        {/if}
      </p>
    </div>
    <button type="button" class="uk-button uk-button-default uk-button-small" onclick={onclose}>Fermer</button>
  </div>

  <div style="display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;">
    <button
      type="button"
      class="uk-button uk-button-primary uk-button-small"
      disabled={parsing}
      onclick={() => fileInputEl?.click()}
    >
      {parsing ? 'Extraction du PDF…' : 'Choisir un fichier .pdf'}
    </button>
    <input
      bind:this={fileInputEl}
      type="file"
      accept="application/pdf,.pdf"
      style="display: none;"
      onchange={handleFileSelect}
    />
    {#if pageCount > 0}
      <span style="font-size: 0.82rem; color: var(--rt-muted);">
        ✓ {pageCount} page{pageCount > 1 ? 's' : ''} extraite{pageCount > 1 ? 's' : ''}
      </span>
    {/if}
  </div>

  {#if errorMsg}
    <div style="padding: 0.5rem 0.7rem; border-radius: 6px; border: 1px solid #f0506e; font-size: 0.84rem;">
      {errorMsg}
    </div>
  {/if}

  {#if markdown}
    <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0.55rem;">
      <label style="font-size: 0.8rem; color: var(--rt-muted);">
        Titre (Doc / Ticket / Projet)
        <input class="uk-input uk-form-small" type="text" bind:value={title} />
      </label>

      <label style="font-size: 0.8rem; color: var(--rt-muted);">
        Clé projet (si génération Projet)
        <input class="uk-input uk-form-small" type="text" maxlength="10" bind:value={projectKey} />
      </label>

      {#if projects.length > 0}
        <label style="font-size: 0.8rem; color: var(--rt-muted);">
          Projet cible (si génération Ticket)
          <select class="uk-select uk-form-small" bind:value={targetProjectId}>
            {#each projects as pr (pr.id)}
              <option value={pr.id}>{pr.key} — {pr.name}</option>
            {/each}
          </select>
        </label>
      {/if}
    </div>

    <HybridEditor
      value={markdown}
      exportTitle={title || 'Import PDF'}
      onchange={(next) => (markdown = next)}
    />

    <div style="display: flex; flex-wrap: wrap; gap: 0.5rem; justify-content: flex-end;">
      <button
        type="button"
        class="uk-button uk-button-primary uk-button-small"
        disabled={busy || !title.trim()}
        onclick={() => runAction(() => onCreateDoc(title.trim(), markdown))}
      >
        📄 Générer un Document
      </button>
      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        disabled={busy || !title.trim() || !targetProjectId}
        onclick={() => runAction(() => onCreateTicket(targetProjectId, title.trim(), markdown))}
      >
        🎫 Générer un Ticket
      </button>
      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        disabled={busy || !title.trim() || projectKey.trim().length < 2}
        onclick={() => runAction(() => onCreateProject(projectKey.trim().toUpperCase(), title.trim(), markdown))}
      >
        📦 Générer un Projet
      </button>
    </div>
  {/if}
</div>

<style>
  .pdf-import-panel {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    border: 1px solid var(--rt-accent);
  }
</style>
