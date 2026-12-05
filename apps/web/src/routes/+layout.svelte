<script lang="ts">
  import '../app.css';
  import { page } from '$app/stores';

  let { children } = $props();

  const navItems = [
    { href: '/', label: 'Tableau de bord R.T.', badge: null },
    { href: '/#notes', label: 'Notes (OneNote)', badge: 'Sprint 2' },
    { href: '/#kanban', label: 'Tickets & Kanban', badge: 'Sprint 3' },
    { href: '/#docs', label: 'Documentation & Cmd+K', badge: 'Sprint 4' },
    { href: '/#gantt', label: 'Planification (Gantt)', badge: 'Sprint 5' },
    { href: '/#ai', label: 'Dictée & Assistant IA', badge: 'Sprint 6' },
    { href: '/settings', label: 'Paramètres & Moteurs', badge: null }
  ];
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
      v0.1.0 — Socle Sprint 1
    </div>
  </aside>

  <main class="rt-main">
    {@render children()}
  </main>
</div>
