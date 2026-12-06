<script lang="ts">
  import { onMount } from 'svelte';
  import HybridEditor from '$lib/components/HybridEditor.svelte';
  import { NotesRepositoryFacade } from '$lib/notes/store';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import type { Notebook, Page, PageRevision, Section } from '$lib/transport/client';

  const store = new NotesRepositoryFacade();
  const ticketStore = new TicketsRepositoryFacade();

  let notebooks = $state<Notebook[]>([]);
  let sections = $state<Section[]>([]);
  let pages = $state<Page[]>([]);
  let revisions = $state<PageRevision[]>([]);

  let selectedNotebookId = $state<string | null>(null);
  let selectedSectionId = $state<string | null>(null);
  let selectedPageId = $state<string | null>(null);

  let backendMode = $state<'rust-backend' | 'browser-local'>('rust-backend');
  let saveStatus = $state('');
  let showRevisions = $state(false);
  let hideNotebooksCol = $state(false);
  let hidePagesCol = $state(false);

  const COL_NB_KEY = 'assistant_rt_notes_hide_notebooks';
  const COL_PG_KEY = 'assistant_rt_notes_hide_pages';

  function toggleNotebooksCol() {
    hideNotebooksCol = !hideNotebooksCol;
    try {
      localStorage.setItem(COL_NB_KEY, hideNotebooksCol ? '1' : '0');
    } catch {}
  }

  function togglePagesCol() {
    hidePagesCol = !hidePagesCol;
    try {
      localStorage.setItem(COL_PG_KEY, hidePagesCol ? '1' : '0');
    } catch {}
  }

  let newNotebookTitle = $state('');
  let newSectionTitle = $state('');
  let newSectionColor = $state('#32d296');
  let newPageTitle = $state('');

  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  let selectedPage = $derived(pages.find((p) => p.id === selectedPageId) ?? null);

  async function loadNotebooks() {
    notebooks = await store.listNotebooks();
    backendMode = store.backendMode;
    if (!selectedNotebookId && notebooks.length > 0) {
      await selectNotebook(notebooks[0].id);
    }
  }

  async function selectNotebook(notebookId: string) {
    selectedNotebookId = notebookId;
    sections = await store.listSections(notebookId);
    selectedSectionId = null;
    pages = [];
    selectedPageId = null;
    if (sections.length > 0) {
      await selectSection(sections[0].id);
    }
  }

  async function selectSection(sectionId: string) {
    selectedSectionId = sectionId;
    pages = await store.listPages(sectionId);
    selectedPageId = pages.length > 0 ? pages[0].id : null;
    showRevisions = false;
    revisions = selectedPageId ? await store.listRevisions(selectedPageId) : [];
  }

  async function selectPage(pageId: string) {
    selectedPageId = pageId;
    revisions = await store.listRevisions(pageId);
  }

  async function handleAddNotebook(e: SubmitEvent) {
    e.preventDefault();
    if (!newNotebookTitle.trim()) return;
    const nb = await store.createNotebook({ title: newNotebookTitle.trim() });
    notebooks = [...notebooks, nb];
    newNotebookTitle = '';
    await selectNotebook(nb.id);
  }

  async function handleAddSection(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedNotebookId || !newSectionTitle.trim()) return;
    const sec = await store.createSection({
      notebook_id: selectedNotebookId,
      title: newSectionTitle.trim(),
      color: newSectionColor
    });
    sections = [...sections, sec];
    newSectionTitle = '';
    await selectSection(sec.id);
  }

  async function handleAddPage(parentPageId: string | null = null) {
    if (!selectedSectionId) return;
    const title = newPageTitle.trim() || (parentPageId ? 'Nouvelle sous-page' : 'Nouvelle page');
    const created = await store.createPage({
      section_id: selectedSectionId,
      parent_page_id: parentPageId,
      title,
      content_md: `# ${title}\n\n`
    });
    pages = [...pages, created];
    newPageTitle = '';
    await selectPage(created.id);
  }

  function scheduleAutosave(pageId: string, nextTitle: string, nextContent: string) {
    saveStatus = 'Modification en cours…';
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      try {
        const updated = await store.updatePage(pageId, {
          title: nextTitle,
          content_md: nextContent
        });
        pages = pages.map((p) => (p.id === updated.id ? updated : p));
        const time = new Date().toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
        saveStatus = `Sauvegardé à ${time}`;
      } catch {
        saveStatus = 'Erreur de sauvegarde';
      }
    }, 650);
  }

  function handleTitleInput(nextTitle: string) {
    if (!selectedPage) return;
    pages = pages.map((p) => (p.id === selectedPage.id ? { ...p, title: nextTitle } : p));
    scheduleAutosave(selectedPage.id, nextTitle, selectedPage.content_md);
  }

  function handleContentChange(nextContent: string) {
    if (!selectedPage) return;
    pages = pages.map((p) => (p.id === selectedPage.id ? { ...p, content_md: nextContent } : p));
    scheduleAutosave(selectedPage.id, selectedPage.title, nextContent);
  }

  async function handleSaveRevision() {
    if (!selectedPage) return;
    await store.updatePage(selectedPage.id, {
      title: selectedPage.title,
      content_md: selectedPage.content_md,
      save_revision: true,
      revision_summary: 'Point de sauvegarde manuel'
    });
    revisions = await store.listRevisions(selectedPage.id);
    saveStatus = 'Révision enregistrée';
  }

  async function handleRestoreRevision(rev: PageRevision) {
    if (!selectedPage) return;
    const updated = await store.updatePage(selectedPage.id, {
      content_md: rev.content_md,
      save_revision: true,
      revision_summary: 'Avant restauration'
    });
    pages = pages.map((p) => (p.id === updated.id ? updated : p));
    revisions = await store.listRevisions(selectedPage.id);
    saveStatus = 'Révision restaurée';
  }

  async function handleTogglePin() {
    if (!selectedPage) return;
    const updated = await store.updatePage(selectedPage.id, {
      is_pinned: !selectedPage.is_pinned
    });
    pages = pages.map((p) => (p.id === updated.id ? updated : p));
  }

  async function handleDeletePage() {
    if (!selectedPage) return;
    await store.deletePage(selectedPage.id);
    pages = pages.filter((p) => p.id !== selectedPage.id);
    selectedPageId = pages.length > 0 ? pages[0].id : null;
  }

  async function handleConvertToTicket() {
    if (!selectedPage) return;
    const projects = await ticketStore.listProjects();
    if (projects.length === 0) {
      saveStatus = 'Créez d’abord un projet dans le Tableau de bord';
      return;
    }
    const created = await ticketStore.createTicket({
      project_id: projects[0].id,
      title: selectedPage.title,
      description_md: selectedPage.content_md,
      source_page_id: selectedPage.id,
      ticket_type: 'task',
      priority: 'medium'
    });
    saveStatus = `Ticket ${created.code} créé dans Kanban`;
  }

  onMount(() => {
    try {
      hideNotebooksCol = localStorage.getItem(COL_NB_KEY) === '1';
      hidePagesCol = localStorage.getItem(COL_PG_KEY) === '1';
    } catch {}
    void loadNotebooks();
  });
</script>

<div
  class="onenote-layout"
  style="grid-template-columns: {hideNotebooksCol ? '' : '230px '}{hidePagesCol ? '' : '230px '}1fr;"
>
  {#if !hideNotebooksCol}
  <!-- Colonne 1 : Carnets & Sections -->
  <section class="onenote-col rt-card" aria-label="Carnets et Sections">
    <div style="display: flex; justify-content: space-between; align-items: center; gap: 0.35rem;">
      <h2 style="margin: 0; font-size: 1rem;">Carnets</h2>
      <div style="display: flex; align-items: center; gap: 0.3rem;">
        <span class="rt-badge-soon">
          {backendMode === 'rust-backend' ? 'Backend Rust' : 'Mode Local'}
        </span>
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          style="padding: 0 0.45rem;"
          onclick={toggleNotebooksCol}
          title="Masquer la colonne Carnets & Sections"
          aria-label="Masquer la colonne Carnets & Sections"
        >
          ◀
        </button>
      </div>
    </div>

    <div style="display: flex; flex-direction: column; gap: 0.25rem; margin-top: 0.5rem;">
      {#each notebooks as nb (nb.id)}
        <button
          type="button"
          class="onenote-item"
          class:selected={nb.id === selectedNotebookId}
          onclick={() => selectNotebook(nb.id)}
        >
          <span class="dot" style="background: {nb.color};"></span>
          <span>{nb.title}</span>
        </button>
      {/each}
    </div>

    <form onsubmit={handleAddNotebook} style="display: flex; gap: 0.35rem; margin-top: 0.6rem;">
      <input
        class="uk-input uk-form-small"
        type="text"
        placeholder="+ Nouveau carnet"
        bind:value={newNotebookTitle}
      />
      <button class="uk-button uk-button-default uk-button-small" type="submit">+</button>
    </form>

    <hr style="border-color: var(--rt-border); margin: 1rem 0;" />

    <h2 style="margin: 0 0 0.5rem; font-size: 1rem;">Sections</h2>
    <div style="display: flex; flex-direction: column; gap: 0.25rem;">
      {#each sections as sec (sec.id)}
        <button
          type="button"
          class="onenote-item"
          class:selected={sec.id === selectedSectionId}
          onclick={() => selectSection(sec.id)}
        >
          <span class="dot" style="background: {sec.color};"></span>
          <span>{sec.title}</span>
        </button>
      {/each}
    </div>

    {#if selectedNotebookId}
      <form onsubmit={handleAddSection} style="display: flex; gap: 0.35rem; margin-top: 0.6rem;">
        <input type="color" bind:value={newSectionColor} aria-label="Couleur de section" style="width: 32px; border: none; background: transparent; cursor: pointer;" />
        <input
          class="uk-input uk-form-small"
          type="text"
          placeholder="+ Nouvelle section"
          bind:value={newSectionTitle}
        />
        <button class="uk-button uk-button-default uk-button-small" type="submit">+</button>
      </form>
    {/if}
  </section>
  {/if}

  {#if !hidePagesCol}
  <!-- Colonne 2 : Pages & Sous-pages -->
  <section class="onenote-col rt-card" aria-label="Pages et Sous-pages">
    <div style="display: flex; justify-content: space-between; align-items: center; gap: 0.35rem; margin-bottom: 0.5rem;">
      <h2 style="margin: 0; font-size: 1rem;">Pages</h2>
      <div style="display: flex; align-items: center; gap: 0.3rem;">
        <button
          type="button"
          class="uk-button uk-button-primary uk-button-small"
          disabled={!selectedSectionId}
          onclick={() => handleAddPage(null)}
        >
          + Page
        </button>
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          style="padding: 0 0.45rem;"
          onclick={togglePagesCol}
          title="Masquer la colonne Pages"
          aria-label="Masquer la colonne Pages"
        >
          ◀
        </button>
      </div>
    </div>

    <input
      class="uk-input uk-form-small"
      type="text"
      placeholder="Titre de la nouvelle page..."
      bind:value={newPageTitle}
      style="margin-bottom: 0.6rem;"
    />

    <div style="display: flex; flex-direction: column; gap: 0.25rem;">
      {#each pages as p (p.id)}
        <button
          type="button"
          class="onenote-item"
          class:selected={p.id === selectedPageId}
          class:subpage={Boolean(p.parent_page_id)}
          onclick={() => selectPage(p.id)}
        >
          <span>{p.is_pinned ? '📌 ' : ''}{p.title}</span>
        </button>
      {:else}
        <p style="font-size: 0.85rem; color: var(--rt-muted);">Aucune page dans cette section.</p>
      {/each}
    </div>

    {#if selectedPage}
      <div style="margin-top: auto; padding-top: 0.75rem; border-top: 1px solid var(--rt-border); display: flex; flex-direction: column; gap: 0.35rem;">
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          onclick={() => handleAddPage(selectedPage.id)}
        >
          + Sous-page
        </button>
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          onclick={handleTogglePin}
        >
          {selectedPage.is_pinned ? 'Désépingler' : 'Épingler'}
        </button>
        <button
          type="button"
          class="uk-button uk-button-danger uk-button-small"
          onclick={handleDeletePage}
        >
          Archiver la page
        </button>
      </div>
    {/if}
  </section>

  {/if}

  <!-- Colonne 3 : Éditeur Hybride WYSIWYG / Split / Markdown -->
  <section class="onenote-editor-col" aria-label="Éditeur de note">
    {#if hideNotebooksCol || hidePagesCol}
      <div style="display: flex; flex-wrap: wrap; gap: 0.4rem;">
        {#if hideNotebooksCol}
          <button
            type="button"
            class="uk-button uk-button-default uk-button-small"
            style="white-space: nowrap;"
            onclick={toggleNotebooksCol}
          >
            ▶ Carnets
          </button>
        {/if}
        {#if hidePagesCol}
          <button
            type="button"
            class="uk-button uk-button-default uk-button-small"
            style="white-space: nowrap;"
            onclick={togglePagesCol}
          >
            ▶ Pages
          </button>
        {/if}
      </div>
    {/if}

    {#if selectedPage}
      <div style="display: flex; align-items: center; gap: 0.5rem;">
        <input
          class="uk-input"
          type="text"
          value={selectedPage.title}
          oninput={(e) => handleTitleInput((e.currentTarget as HTMLInputElement).value)}
          aria-label="Titre de la page"
          style="font-size: 1.25rem; font-weight: 700;"
        />
        <button
          type="button"
          class="uk-button uk-button-primary uk-button-small"
          onclick={handleConvertToTicket}
          title="Transformer cette note en ticket dans le Kanban"
        >
          → Ticket Kanban
        </button>
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          onclick={() => (showRevisions = !showRevisions)}
        >
          Historique ({revisions.length})
        </button>
      </div>

      {#if showRevisions}
        <div class="rt-card" style="padding: 0.85rem;">
          <h3 style="margin: 0 0 0.5rem; font-size: 0.95rem;">Historique des révisions</h3>
          {#if revisions.length === 0}
            <p style="margin: 0; font-size: 0.85rem; color: var(--rt-muted);">
              Aucune révision enregistrée. Cliquez sur <strong>Révision</strong> dans la barre d'outils pour créer un point de restauration.
            </p>
          {:else}
            <ul class="uk-list uk-list-divider" style="margin: 0;">
              {#each revisions as rev (rev.id)}
                <li style="display: flex; justify-content: space-between; align-items: center; gap: 0.5rem;">
                  <span style="font-size: 0.85rem;">
                    <strong>{new Date(rev.created_at).toLocaleString('fr-FR')}</strong> — {rev.summary ?? 'Révision'}
                  </span>
                  <button
                    type="button"
                    class="uk-button uk-button-default uk-button-small"
                    onclick={() => handleRestoreRevision(rev)}
                  >
                    Restaurer
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}

      <HybridEditor
        value={selectedPage.content_md}
        exportTitle={selectedPage.title}
        onchange={handleContentChange}
        onSaveSnapshot={handleSaveRevision}
        statusText={saveStatus}
      />
    {:else}
      <div class="rt-card" style="text-align: center; padding: 3rem;">
        <p style="color: var(--rt-muted); margin: 0;">
          Sélectionnez ou créez une page pour démarrer la prise de notes.
        </p>
      </div>
    {/if}
  </section>
</div>

<style>
  .onenote-layout {
    display: grid;
    grid-template-columns: 230px 230px 1fr;
    gap: 1rem;
    min-height: calc(100vh - 3.5rem);
  }

  .onenote-layout.editor-focus {
    grid-template-columns: 1fr;
  }

  .onenote-col {
    display: flex;
    flex-direction: column;
    padding: 0.9rem;
  }

  .onenote-editor-col {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    min-width: 0;
  }

  .onenote-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    text-align: left;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 0.45rem 0.6rem;
    color: var(--rt-text);
    cursor: pointer;
    font-size: 0.9rem;
  }

  .onenote-item:hover {
    background: var(--rt-surface-alt);
  }

  .onenote-item.selected {
    background: var(--rt-surface-alt);
    border-color: var(--rt-accent);
    color: var(--rt-heading);
    font-weight: 600;
  }

  .onenote-item.subpage {
    padding-left: 1.4rem;
    font-size: 0.85rem;
  }

  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
  }
</style>
