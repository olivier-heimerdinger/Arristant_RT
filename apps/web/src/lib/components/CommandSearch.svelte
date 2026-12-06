<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import {
    createTransportClient,
    type SearchEntityType,
    type SearchHit
  } from '$lib/transport/client';

  interface Props {
    open: boolean;
    onclose: () => void;
  }

  let { open, onclose }: Props = $props();

  const client = createTransportClient();

  let dialogEl = $state<HTMLDialogElement | null>(null);
  let inputEl = $state<HTMLInputElement | null>(null);
  let query = $state('');
  let entityFilter = $state<SearchEntityType | null>(null);
  let hits = $state<SearchHit[]>([]);
  let loading = $state(false);
  let sourceLabel = $state('Meilisearch / Rust');

  let timer: ReturnType<typeof setTimeout> | null = null;

  $effect(() => {
    if (!dialogEl) return;
    if (open && !dialogEl.open) {
      dialogEl.showModal();
      requestAnimationFrame(() => inputEl?.focus());
    } else if (!open && dialogEl.open) {
      dialogEl.close();
    }
  });

  function searchLocalFallback(q: string, filter: SearchEntityType | null): SearchHit[] {
    const needle = q.toLowerCase();
    const results: SearchHit[] = [];

    try {
      const notesRaw = localStorage.getItem('assistant_rt_notes_v1');
      if (notesRaw) {
        const parsed = JSON.parse(notesRaw) as {
          pages?: Array<{ id: string; title: string; content_md: string; kind: 'note' | 'doc'; deleted_at: string | null }>;
        };
        for (const p of parsed.pages ?? []) {
          if (p.deleted_at) continue;
          const kind: SearchEntityType = p.kind === 'doc' ? 'doc' : 'note';
          if (filter && filter !== kind) continue;
          if (p.title.toLowerCase().includes(needle) || p.content_md.toLowerCase().includes(needle)) {
            results.push({
              id: p.id,
              entity_type: kind,
              title: p.title,
              snippet: p.content_md.slice(0, 140),
              score: p.title.toLowerCase().includes(needle) ? 10 : 5
            });
          }
        }
      }

      if (!filter || filter === 'ticket') {
        const ticketsRaw = localStorage.getItem('assistant_rt_tickets_v1');
        if (ticketsRaw) {
          const parsed = JSON.parse(ticketsRaw) as {
            tickets?: Array<{ id: string; code: string; title: string; description_md: string; deleted_at: string | null }>;
          };
          for (const t of parsed.tickets ?? []) {
            if (t.deleted_at) continue;
            if (
              t.code.toLowerCase().includes(needle) ||
              t.title.toLowerCase().includes(needle) ||
              t.description_md.toLowerCase().includes(needle)
            ) {
              results.push({
                id: t.id,
                entity_type: 'ticket',
                title: `[${t.code}] ${t.title}`,
                snippet: t.description_md.slice(0, 140),
                score: 10
              });
            }
          }
        }
      }
    } catch {
      // ignore local parse errors
    }

    return results.slice(0, 20);
  }

  async function runSearch() {
    const q = query.trim();
    if (!q) {
      hits = [];
      return;
    }
    loading = true;
    try {
      hits = await client.searchAll(q, entityFilter);
      sourceLabel = 'Backend Rust / Meilisearch';
    } catch {
      hits = searchLocalFallback(q, entityFilter);
      sourceLabel = 'Recherche locale navigateur';
    } finally {
      loading = false;
    }
  }

  function scheduleSearch() {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => void runSearch(), 150);
  }

  function selectHit(hit: SearchHit) {
    onclose();
    if (hit.entity_type === 'ticket') {
      void goto('/kanban');
    } else if (hit.entity_type === 'doc') {
      void goto('/docs');
    } else {
      void goto('/notes');
    }
  }

  function badgeLabel(t: SearchEntityType): string {
    if (t === 'doc') return 'Documentation';
    if (t === 'ticket') return 'Ticket';
    return 'Note';
  }

  onMount(() => {
    const onKeydown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        if (open) onclose();
      }
    };
    window.addEventListener('keydown', onKeydown);
    return () => window.removeEventListener('keydown', onKeydown);
  });
</script>

<dialog
  bind:this={dialogEl}
  class="cmdk-dialog"
  oncancel={(e) => {
    e.preventDefault();
    onclose();
  }}
  onclick={(e) => {
    if (e.target === dialogEl) onclose();
  }}
  aria-label="Recherche globale Assistant R.T."
>
  <div class="cmdk-box">
    <div class="cmdk-header">
      <input
        bind:this={inputEl}
        class="uk-input"
        type="search"
        placeholder="Rechercher dans Notes, Documentation et Tickets…"
        bind:value={query}
        oninput={scheduleSearch}
      />
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={onclose}>
        Échap
      </button>
    </div>

    <div class="cmdk-facets">
      {#each [
        { id: null, label: 'Tous' },
        { id: 'note', label: 'Notes' },
        { id: 'doc', label: 'Documentation' },
        { id: 'ticket', label: 'Tickets' }
      ] as f}
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-primary={entityFilter === f.id}
          class:uk-button-default={entityFilter !== f.id}
          onclick={() => {
            entityFilter = f.id as SearchEntityType | null;
            void runSearch();
          }}
        >
          {f.label}
        </button>
      {/each}
      <span style="margin-left: auto; font-size: 0.75rem; color: var(--rt-muted);">
        {sourceLabel}
      </span>
    </div>

    <div class="cmdk-results">
      {#if loading}
        <p style="padding: 1rem; color: var(--rt-muted); margin: 0;">Recherche en cours…</p>
      {:else if query.trim() === ''}
        <p style="padding: 1rem; color: var(--rt-muted); margin: 0;">
          Tapez un mot-clé, un code ticket (ex. <code>INFRA-1</code>) ou un sujet technique.
        </p>
      {:else if hits.length === 0}
        <p style="padding: 1rem; color: var(--rt-muted); margin: 0;">
          Aucun résultat trouvé pour « {query} ».
        </p>
      {:else}
        {#each hits as hit (hit.id)}
          <button type="button" class="cmdk-hit" onclick={() => selectHit(hit)}>
            <div style="display: flex; justify-content: space-between; align-items: center; gap: 0.5rem;">
              <strong>{hit.title}</strong>
              <span class="rt-badge-soon">{badgeLabel(hit.entity_type)}</span>
            </div>
            {#if hit.snippet}
              <div style="font-size: 0.82rem; color: var(--rt-muted); margin-top: 0.25rem; text-align: left;">
                {hit.snippet}
              </div>
            {/if}
          </button>
        {/each}
      {/if}
    </div>
  </div>
</dialog>

<style>
  .cmdk-dialog {
    padding: 0;
    border: none;
    background: transparent;
    max-width: 680px;
    width: calc(100% - 2rem);
    margin-top: 8vh;
  }

  .cmdk-dialog::backdrop {
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(2px);
  }

  .cmdk-box {
    background: var(--rt-surface);
    border: 1px solid var(--rt-border);
    border-radius: 12px;
    overflow: hidden;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.35);
  }

  .cmdk-header {
    display: flex;
    gap: 0.5rem;
    padding: 0.85rem;
    border-bottom: 1px solid var(--rt-border);
  }

  .cmdk-facets {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem;
    padding: 0.6rem 0.85rem;
    background: var(--rt-surface-alt);
    border-bottom: 1px solid var(--rt-border);
  }

  .cmdk-results {
    max-height: 52vh;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
  }

  .cmdk-hit {
    width: 100%;
    text-align: left;
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--rt-border);
    padding: 0.75rem 0.9rem;
    color: var(--rt-text);
    cursor: pointer;
  }

  .cmdk-hit:hover {
    background: var(--rt-surface-alt);
  }
</style>
