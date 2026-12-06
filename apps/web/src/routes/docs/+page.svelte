<script lang="ts">
  import { onMount } from 'svelte';
  import HybridEditor from '$lib/components/HybridEditor.svelte';
  import { NotesRepositoryFacade } from '$lib/notes/store';
  import {
    createTransportClient,
    type Notebook,
    type Page,
    type Section
  } from '$lib/transport/client';

  const noteStore = new NotesRepositoryFacade();
  const transport = createTransportClient();

  let docBooks = $state<Notebook[]>([]);
  let sections = $state<Section[]>([]);
  let pages = $state<Page[]>([]);

  let selectedBookId = $state<string | null>(null);
  let selectedSectionId = $state<string | null>(null);
  let selectedPageId = $state<string | null>(null);

  let newDocTitle = $state('');
  let newSectionTitle = $state('');
  let statusMsg = $state('');
  let hideNavCol = $state(false);
  let hideTocCol = $state(false);
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  let selectedPage = $derived(pages.find((p) => p.id === selectedPageId) ?? null);

  interface TocItem {
    level: number;
    text: string;
  }

  let toc = $derived<TocItem[]>(
    (selectedPage?.content_md ?? '')
      .split('\n')
      .map((line) => {
        const m = line.match(/^(#{1,3})\s+(.+)/);
        return m ? { level: m[1].length, text: m[2].trim() } : null;
      })
      .filter((x): x is TocItem => x !== null)
  );

  async function initDocs() {
    const allBooks = await noteStore.listNotebooks();
    let docs = allBooks.filter((b) => b.is_documentation);

    if (docs.length === 0) {
      const createdBook = await noteStore.createNotebook({
        title: 'Base Documentaire Technique',
        color: '#805ad5',
        is_documentation: true
      });
      const createdSec = await noteStore.createSection({
        notebook_id: createdBook.id,
        title: 'Procédures & Architecture',
        color: '#805ad5'
      });
      await noteStore.createPage({
        section_id: createdSec.id,
        title: 'Procédure de Déploiement Podman',
        kind: 'doc',
        content_md: [
          '# Procédure de Déploiement Podman',
          '',
          '## 1. Prérequis',
          '- Podman `>= 5.0` et `podman-compose`',
          '- Fichier `infra/.env` configuré',
          '',
          '## 2. Lancement de la stack',
          '```sh',
          'podman compose -f infra/compose.yml --env-file infra/.env up -d --build',
          '```',
          '',
          '## 3. Vérification',
          '- API Health : `GET /api/v1/health`',
          '- Meilisearch : port `7700`'
        ].join('\n')
      });
      docs = [createdBook];
    }

    docBooks = docs;
    await selectBook(docs[0].id);
  }

  async function selectBook(bookId: string) {
    selectedBookId = bookId;
    sections = await noteStore.listSections(bookId);
    selectedSectionId = null;
    pages = [];
    selectedPageId = null;
    if (sections.length > 0) {
      await selectSection(sections[0].id);
    }
  }

  async function selectSection(sectionId: string) {
    selectedSectionId = sectionId;
    pages = await noteStore.listPages(sectionId);
    selectedPageId = pages[0]?.id ?? null;
  }

  async function handleAddSection(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedBookId || !newSectionTitle.trim()) return;
    const sec = await noteStore.createSection({
      notebook_id: selectedBookId,
      title: newSectionTitle.trim(),
      color: '#805ad5'
    });
    sections = [...sections, sec];
    newSectionTitle = '';
    await selectSection(sec.id);
  }

  async function handleAddDoc(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedSectionId || !newDocTitle.trim()) return;
    const created = await noteStore.createPage({
      section_id: selectedSectionId,
      title: newDocTitle.trim(),
      kind: 'doc',
      content_md: `# ${newDocTitle.trim()}\n\n## Contexte\n\n## Procédure\n`
    });
    pages = [...pages, created];
    newDocTitle = '';
    selectedPageId = created.id;
  }

  function scheduleSave(pageId: string, title: string, content: string) {
    statusMsg = 'Enregistrement…';
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      const updated = await noteStore.updatePage(pageId, { title, content_md: content });
      pages = pages.map((p) => (p.id === updated.id ? updated : p));
      statusMsg = 'Sauvegardé & indexé';
    }, 650);
  }

  function exportMarkdown() {
    if (!selectedPage) return;
    const blob = new Blob([selectedPage.content_md], { type: 'text/markdown;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${selectedPage.slug || 'document'}.md`;
    a.click();
    URL.revokeObjectURL(url);
  }

  async function triggerReindex() {
    statusMsg = 'Réindexation en cours…';
    try {
      const res = await transport.reindexSearch();
      statusMsg = `${res.indexed} documents réindexés (${res.engine})`;
    } catch {
      statusMsg = 'Réindexation indisponible hors backend Rust';
    }
  }

  onMount(() => {
    void initDocs();
  });
</script>

<section style="display: flex; flex-direction: column; gap: 1rem;">
  <header style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.75rem;">
    <div>
      <h1 style="margin: 0; font-size: 1.5rem;">Base Documentaire & Recherche</h1>
      <p style="margin: 0.2rem 0 0; color: var(--rt-muted); font-size: 0.88rem;">
        Utilisez <kbd>⌘K</kbd> / <kbd>Ctrl+K</kbd> n'importe où pour rechercher instantanément dans toute votre base.
      </p>
    </div>
    <div style="display: flex; flex-wrap: wrap; gap: 0.45rem;">
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (hideNavCol = !hideNavCol)}>
        {hideNavCol ? '▶ Domaines' : '◀ Domaines'}
      </button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (hideTocCol = !hideTocCol)}>
        {hideTocCol ? '◀ Sommaire' : 'Sommaire ▶'}
      </button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={triggerReindex}>
        Réindexer Meilisearch
      </button>
      <button
        type="button"
        class="uk-button uk-button-primary uk-button-small"
        disabled={!selectedPage}
        onclick={exportMarkdown}
      >
        Exporter .md
      </button>
    </div>
  </header>

  <div
    class="docs-layout"
    style="grid-template-columns: {hideNavCol ? '' : '240px '}1fr{hideTocCol ? '' : ' 220px'};"
  >
    {#if !hideNavCol}
    <!-- Colonne gauche : Arborescence documentaire -->
    <aside class="rt-card" style="display: flex; flex-direction: column; gap: 0.75rem; padding: 0.9rem;">
      <h2 style="margin: 0; font-size: 0.95rem;">Domaines / Sections</h2>
      <div style="display: flex; flex-direction: column; gap: 0.25rem;">
        {#each sections as sec (sec.id)}
          <button
            type="button"
            class="doc-nav-btn"
            class:active={sec.id === selectedSectionId}
            onclick={() => selectSection(sec.id)}
          >
            {sec.title}
          </button>
        {/each}
      </div>

      <form onsubmit={handleAddSection} style="display: flex; gap: 0.35rem;">
        <input class="uk-input uk-form-small" type="text" placeholder="+ Domaine" bind:value={newSectionTitle} />
        <button class="uk-button uk-button-default uk-button-small" type="submit">+</button>
      </form>

      <hr style="border-color: var(--rt-border); margin: 0.25rem 0;" />

      <h2 style="margin: 0; font-size: 0.95rem;">Documents</h2>
      <div style="display: flex; flex-direction: column; gap: 0.25rem;">
        {#each pages as p (p.id)}
          <button
            type="button"
            class="doc-nav-btn"
            class:active={p.id === selectedPageId}
            onclick={() => (selectedPageId = p.id)}
          >
            {p.title}
          </button>
        {/each}
      </div>

      <form onsubmit={handleAddDoc} style="display: flex; gap: 0.35rem; margin-top: auto;">
        <input class="uk-input uk-form-small" type="text" placeholder="+ Nouveau doc" bind:value={newDocTitle} />
        <button class="uk-button uk-button-primary uk-button-small" type="submit">+</button>
      </form>
    </aside>
    {/if}

    <!-- Colonne centrale : Éditeur hybride -->
    <div style="display: flex; flex-direction: column; gap: 0.75rem; min-width: 0;">
      {#if selectedPage}
        <input
          class="uk-input"
          type="text"
          value={selectedPage.title}
          oninput={(e) => {
            const next = (e.currentTarget as HTMLInputElement).value;
            pages = pages.map((p) => (p.id === selectedPage.id ? { ...p, title: next } : p));
            scheduleSave(selectedPage.id, next, selectedPage.content_md);
          }}
          style="font-size: 1.2rem; font-weight: 700;"
          aria-label="Titre du document"
        />
        <HybridEditor
          value={selectedPage.content_md}
          exportTitle={selectedPage.title}
          statusText={statusMsg}
          onchange={(next) => {
            pages = pages.map((p) => (p.id === selectedPage.id ? { ...p, content_md: next } : p));
            scheduleSave(selectedPage.id, selectedPage.title, next);
          }}
        />
      {:else}
        <div class="rt-card">Sélectionnez ou créez un document.</div>
      {/if}
    </div>

    {#if !hideTocCol}
    <!-- Colonne droite : Table des matières automatique -->
    <aside class="rt-card" style="padding: 0.9rem;">
      <h2 style="margin: 0 0 0.6rem; font-size: 0.95rem;">Sommaire automatique</h2>
      {#if toc.length === 0}
        <p style="font-size: 0.82rem; color: var(--rt-muted); margin: 0;">
          Ajoutez des titres (<code>#</code>, <code>##</code>, <code>###</code>) pour générer le sommaire.
        </p>
      {:else}
        <ul style="list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 0.35rem;">
          {#each toc as item}
            <li style="padding-left: {(item.level - 1) * 0.75}rem; font-size: 0.85rem; color: var(--rt-muted);">
              {item.text}
            </li>
          {/each}
        </ul>
      {/if}
    </aside>
    {/if}
  </div>
</section>

<style>
  .docs-layout {
    display: grid;
    grid-template-columns: 240px 1fr 220px;
    gap: 1rem;
    min-height: calc(100vh - 7rem);
  }

  .doc-nav-btn {
    width: 100%;
    text-align: left;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 0.45rem 0.6rem;
    color: var(--rt-text);
    cursor: pointer;
    font-size: 0.88rem;
  }

  .doc-nav-btn:hover,
  .doc-nav-btn.active {
    background: var(--rt-surface-alt);
    border-color: var(--rt-accent);
    color: var(--rt-heading);
    font-weight: 600;
  }
</style>
