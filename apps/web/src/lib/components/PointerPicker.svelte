<script lang="ts">
  import { onMount } from 'svelte';
  import { FilesRepositoryFacade } from '$lib/files/store';
  import { NotesRepositoryFacade } from '$lib/notes/store';
  import {
    buildPointerMarkdown,
    docToPointer,
    fileToPointer,
    projectToPointer,
    ticketToPointer,
    type PointerItem,
    type PointerKind
  } from '$lib/pointers/pointers';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import { createTransportClient } from '$lib/transport/client';

  interface Props {
    onpick: (markdownSnippet: string, item: PointerItem) => void;
    onclose: () => void;
  }

  let { onpick, onclose }: Props = $props();

  const transport = createTransportClient();
  const fileStore = new FilesRepositoryFacade(transport);
  const noteStore = new NotesRepositoryFacade(transport);
  const ticketStore = new TicketsRepositoryFacade(transport);

  let loading = $state(true);
  let activeTab = $state<'all' | PointerKind>('all');
  let query = $state('');
  let items = $state<PointerItem[]>([]);

  let filtered = $derived(
    items.filter((item) => {
      if (activeTab !== 'all' && item.kind !== activeTab) return false;
      const q = query.trim().toLowerCase();
      if (!q) return true;
      return item.label.toLowerCase().includes(q) || (item.subtitle?.toLowerCase().includes(q) ?? false);
    })
  );

  async function loadAllTargets() {
    loading = true;
    const collected: PointerItem[] = [];

    try {
      const files = await fileStore.listFiles();
      for (const f of files) collected.push(fileToPointer(f));
    } catch {
      // ignore
    }

    try {
      const books = await noteStore.listNotebooks();
      for (const book of books) {
        const secs = await noteStore.listSections(book.id);
        for (const sec of secs) {
          const pages = await noteStore.listPages(sec.id);
          for (const p of pages) collected.push(docToPointer(p));
        }
      }
    } catch {
      // ignore
    }

    try {
      const projects = await transport.listProjects();
      for (const pr of projects) {
        collected.push(projectToPointer(pr));
        const tickets = await ticketStore.listTickets(pr.id);
        for (const t of tickets) collected.push(ticketToPointer(t));
      }
    } catch {
      // fallback local tickets if any
      try {
        const tickets = await ticketStore.listTickets('local-default');
        for (const t of tickets) collected.push(ticketToPointer(t));
      } catch {
        // ignore
      }
    }

    items = collected;
    loading = false;
  }

  onMount(() => {
    void loadAllTargets();
  });
</script>

<div class="pointer-picker">
  <div style="display: flex; flex-wrap: wrap; gap: 0.4rem; align-items: center; justify-content: space-between;">
    <strong style="font-size: 0.84rem;">📌 Insérer un pointeur (Fichier, Doc, Ticket ou Projet)</strong>
    <button type="button" class="uk-button uk-button-default uk-button-small" onclick={onclose}>Fermer</button>
  </div>

  <div style="display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;">
    <input
      class="uk-input uk-form-small"
      type="search"
      placeholder="Filtrer par nom, code ticket, fichier…"
      bind:value={query}
      style="flex: 1; min-width: 180px;"
    />
    <div style="display: flex; gap: 0.2rem; flex-wrap: wrap;">
      {#each [['all', 'Tous'], ['file', '📎 Fichiers'], ['doc', '📄 Docs'], ['ticket', '🎫 Tickets'], ['project', '📦 Projets']] as [tab, label]}
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-primary={activeTab === tab}
          class:uk-button-default={activeTab !== tab}
          onclick={() => (activeTab = tab as 'all' | PointerKind)}
        >
          {label}
        </button>
      {/each}
    </div>
  </div>

  <div class="pointer-list">
    {#if loading}
      <span style="font-size: 0.8rem; color: var(--rt-muted);">Chargement des ressources…</span>
    {:else if filtered.length === 0}
      <span style="font-size: 0.8rem; color: var(--rt-muted);">Aucune ressource correspondante.</span>
    {:else}
      {#each filtered.slice(0, 30) as item (`${item.kind}-${item.id}`)}
        <button
          type="button"
          class="pointer-row"
          onclick={() => onpick(buildPointerMarkdown(item), item)}
        >
          <span>
            {#if item.kind === 'file'}📎{:else if item.kind === 'doc'}📄{:else if item.kind === 'ticket'}🎫{:else}📦{/if}
            {item.label}
          </span>
          <span style="font-size: 0.72rem; color: var(--rt-muted);">Insérer</span>
        </button>
      {/each}
    {/if}
  </div>
</div>

<style>
  .pointer-picker {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 0.65rem 0.75rem;
    background: var(--rt-surface-alt);
    border-bottom: 1px solid var(--rt-border);
  }

  .pointer-list {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    max-height: 190px;
    overflow-y: auto;
  }

  .pointer-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    text-align: left;
    background: var(--rt-surface);
    border: 1px solid var(--rt-border);
    border-radius: 5px;
    padding: 0.35rem 0.55rem;
    color: var(--rt-text);
    cursor: pointer;
    font-size: 0.83rem;
  }

  .pointer-row:hover {
    border-color: var(--rt-accent);
    color: var(--rt-heading);
  }
</style>
