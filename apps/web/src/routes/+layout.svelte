<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { page } from '$app/stores';
  import CommandSearch from '$lib/components/CommandSearch.svelte';

  let { children } = $props();
  let searchOpen = $state(false);

  const navItems = [
    { href: '/', label: 'Tableau de bord R.T.', badge: null },
    { href: '/notes', label: 'Notes (OneNote)', badge: null },
    { href: '/kanban', label: 'Tickets & Kanban', badge: null },
    { href: '/docs', label: 'Documentation & Cmd+K', badge: null },
    { href: '/#gantt', label: 'Planification (Gantt)', badge: 'Sprint 5' },
    { href: '/#ai', label: 'Dictée & Assistant IA', badge: 'Sprint 6' },
    { href: '/settings', label: 'Paramètres & Moteurs', badge: null }
  ];

  onMount(() => {
    const onKeydown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        searchOpen = !searchOpen;
      }
    };
    window.addEventListener('keydown', onKeydown);
    return () => window.removeEventListener('keydown', onKeydown);
  });
</script>

<div class="rt-shell">
  <aside class="rt-sidebar" aria-label="Navigation principale">
    <div>
      <div style="font-weight: 700; font-size: 1.15rem; letter-spacing: -0.01em;">
        Assistant R.T.
      </div>
      <div style="font-size: 0.8rem; color: var(--rt-muted);">
        Poste de Pilotage Technique
      </div>
    </div>

    <button
      type="button"
      class="uk-button uk-button-default uk-button-small"
      style="display: flex; justify-content: space-between; align-items: center; width: 100%;"
      onclick={() => (searchOpen = true)}
    >
      <span>Rechercher…</span>
      <kbd style="font-size: 0.72rem; opacity: 0.8;">⌘K</kbd>
    </button>

    <nav style="display: flex; flex-direction: column; gap: 0.25rem;">
      {#each navItems as item}
        <a
          href={item.href}
          class="rt-nav-link"
          class:active={$page.url.pathname === item.href}
        >
          <span>{item.label}</span>
          {#if item.badge}
            <span class="rt-badge-soon">{item.badge}</span>
          {/if}
        </a>
      {/each}
    </nav>

    <div style="margin-top: auto; font-size: 0.75rem; color: var(--rt-muted);">
      v0.4.0 — Sprint 4 (Docs & Search)
    </div>
  </aside>

  <main class="rt-main">
    {@render children()}
  </main>
</div>

<CommandSearch open={searchOpen} onclose={() => (searchOpen = false)} />
