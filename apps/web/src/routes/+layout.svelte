<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { page } from '$app/stores';
  import CommandSearch from '$lib/components/CommandSearch.svelte';
  import {
    createTransportClient,
    getActiveWorkspaceId,
    setActiveWorkspaceId,
    type AuthUser,
    type Workspace
  } from '$lib/transport/client';

  let { children } = $props();
  let searchOpen = $state(false);
  let sidebarCollapsed = $state(false);
  let currentUser = $state<AuthUser | null>(null);
  let workspaces = $state<Workspace[]>([]);
  let activeWorkspaceId = $state<string>('');
  let showNewWsForm = $state(false);
  let newWsName = $state('');

  const SIDEBAR_KEY = 'assistant_rt_sidebar_collapsed';

  const navItems = [
    { href: '/', label: 'Tableau de bord R.T.', badge: null },
    { href: '/notes', label: 'Notes (OneNote)', badge: null },
    { href: '/kanban', label: 'Tickets & Kanban', badge: null },
    { href: '/docs', label: 'Documentation & Cmd+K', badge: null },
    { href: '/gantt', label: 'Planification (Gantt)', badge: null },
    { href: '/ai', label: 'Dictée & Assistant IA', badge: null },
    { href: '/settings', label: 'Paramètres & Moteurs', badge: null }
  ];

  function toggleSidebar() {
    sidebarCollapsed = !sidebarCollapsed;
    try {
      localStorage.setItem(SIDEBAR_KEY, sidebarCollapsed ? '1' : '0');
    } catch {
      // ignore
    }
  }

  function switchWorkspace(wsId: string) {
    activeWorkspaceId = wsId;
    setActiveWorkspaceId(wsId);
    window.location.reload();
  }

  async function handleCreateGuestWorkspace(e: SubmitEvent) {
    e.preventDefault();
    if (!newWsName.trim()) return;
    try {
      const client = createTransportClient();
      const created = await client.createWorkspace({
        name: newWsName.trim(),
        is_guest: true
      });
      workspaces = [...workspaces, created];
      newWsName = '';
      showNewWsForm = false;
      switchWorkspace(created.id);
    } catch {
      // ignore offline error
    }
  }

  onMount(() => {
    try {
      sidebarCollapsed = localStorage.getItem(SIDEBAR_KEY) === '1';
    } catch {
      // ignore
    }

    const client = createTransportClient();
    client
      .getAuthMe()
      .then((u) => {
        currentUser = u;
      })
      .catch(() => {
        currentUser = null;
      });

    client
      .listWorkspaces()
      .then((list) => {
        workspaces = list;
        const saved = getActiveWorkspaceId();
        if (saved && list.some((w) => w.id === saved)) {
          activeWorkspaceId = saved;
        } else if (list.length > 0) {
          activeWorkspaceId = list[0].id;
          setActiveWorkspaceId(list[0].id);
        }
      })
      .catch(() => {
        workspaces = [];
      });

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

<div class="rt-shell" class:sidebar-collapsed={sidebarCollapsed}>
  {#if !sidebarCollapsed}
    <aside class="rt-sidebar" aria-label="Navigation principale">
      <div style="display: flex; justify-content: space-between; align-items: flex-start; gap: 0.5rem;">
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
          style="padding: 0 0.5rem;"
          onclick={toggleSidebar}
          title="Masquer le menu latéral"
          aria-label="Masquer le menu latéral"
        >
          ◀
        </button>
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

      <div style="margin-top: auto; display: flex; flex-direction: column; gap: 0.45rem; font-size: 0.75rem; color: var(--rt-muted);">
        {#if workspaces.length > 0}
          <div style="padding: 0.5rem 0.6rem; border: 1px solid var(--rt-border); border-radius: 6px; background: var(--rt-surface); display: flex; flex-direction: column; gap: 0.35rem;">
            <div style="display: flex; justify-content: space-between; align-items: center;">
              <strong style="font-size: 0.75rem;">Espace actif</strong>
              <button
                type="button"
                class="uk-button uk-button-default uk-button-small"
                style="padding: 0 0.4rem; line-height: 20px; font-size: 0.72rem;"
                onclick={() => (showNewWsForm = !showNewWsForm)}
                title="Créer un nouvel espace invité isolé"
              >
                + Invité
              </button>
            </div>
            <select
              class="uk-select uk-form-small"
              value={activeWorkspaceId}
              onchange={(e) => switchWorkspace((e.currentTarget as HTMLSelectElement).value)}
              aria-label="Sélectionner l'espace de travail"
            >
              {#each workspaces as ws (ws.id)}
                <option value={ws.id}>{ws.is_guest ? '👤 ' : '🏠 '}{ws.name}</option>
              {/each}
            </select>
            {#if showNewWsForm}
              <form onsubmit={handleCreateGuestWorkspace} style="display: flex; gap: 0.25rem;">
                <input
                  class="uk-input uk-form-small"
                  type="text"
                  placeholder="Nom de l'espace…"
                  bind:value={newWsName}
                  required
                />
                <button class="uk-button uk-button-primary uk-button-small" type="submit">OK</button>
              </form>
            {/if}
          </div>
        {/if}

        {#if currentUser}
          <div style="padding: 0.45rem 0.6rem; border: 1px solid var(--rt-border); border-radius: 6px; background: var(--rt-surface);">
            <strong style="font-size: 0.8rem;">
              {currentUser.display_name ?? currentUser.username}
            </strong>
            <div style="font-size: 0.72rem; color: var(--rt-muted);">
              {currentUser.authenticated ? `Authelia (${currentUser.username})` : 'Session locale'}
            </div>
          </div>
        {/if}
        <div>v1.1.0 — Assistant R.T.</div>
      </div>
    </aside>
  {/if}

  <main class="rt-main">
    {#if sidebarCollapsed}
      <div style="display: flex; gap: 0.45rem; margin-bottom: 0.85rem;">
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          onclick={toggleSidebar}
          title="Afficher le menu latéral"
        >
          ☰ Menu
        </button>
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          onclick={() => (searchOpen = true)}
        >
          ⌘K Recherche
        </button>
      </div>
    {/if}
    {@render children()}
  </main>
</div>

<CommandSearch open={searchOpen} onclose={() => (searchOpen = false)} />
