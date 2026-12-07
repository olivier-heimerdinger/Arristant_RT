<script lang="ts">
  import { onMount } from 'svelte';
  import HybridEditor from '$lib/components/HybridEditor.svelte';
  import {
    FoldersRepositoryFacade,
    flattenFolderTree,
    wouldCreateFolderCycle
  } from '$lib/folders/store';
  import { NotesRepositoryFacade } from '$lib/notes/store';
  import {
    createTransportClient,
    type Folder,
    type Notebook,
    type Page,
    type Section
  } from '$lib/transport/client';

  const noteStore = new NotesRepositoryFacade();
  const folderStore = new FoldersRepositoryFacade();
  const transport = createTransportClient();

  let docBooks = $state<Notebook[]>([]);
  let sections = $state<Section[]>([]);
  let pages = $state<Page[]>([]);
  let folders = $state<Folder[]>([]);

  let selectedBookId = $state<string | null>(null);
  let selectedSectionId = $state<string | null>(null);
  let selectedPageId = $state<string | null>(null);

  /** 'all' | 'root' | folderId */
  let folderFilter = $state<string>('all');

  let newDocTitle = $state('');
  let newSectionTitle = $state('');
  let newFolderName = $state('');
  let newFolderInSelected = $state(false);

  // Édition de dossier sélectionné
  let editingFolderId = $state<string | null>(null);
  let renameFolderValue = $state('');
  let moveFolderTarget = $state<string>('');
  let confirmDeleteFolderId = $state<string | null>(null);

  // Actions document
  let confirmDeleteDocId = $state<string | null>(null);

  let statusMsg = $state('');
  let errorMsg = $state('');
  let hideNavCol = $state(false);
  let hideTocCol = $state(false);
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  let folderTree = $derived(flattenFolderTree(folders));
  let activeFolder = $derived(
    folderFilter !== 'all' && folderFilter !== 'root'
      ? folders.find((f) => f.id === folderFilter) ?? null
      : null
  );
  let visiblePages = $derived(
    pages.filter((p) => {
      if (folderFilter === 'all') return true;
      if (folderFilter === 'root') return !p.folder_id;
      return p.folder_id === folderFilter;
    })
  );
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

  function countDocsInFolder(folderId: string | null): number {
    if (folderId === null) return pages.filter((p) => !p.folder_id).length;
    return pages.filter((p) => p.folder_id === folderId).length;
  }

  function folderPathById(folderId: string | null): string {
    if (!folderId) return 'Sans dossier (racine)';
    return folderTree.find((n) => n.folder.id === folderId)?.pathLabel ?? 'Dossier';
  }

  async function initDocs() {
    errorMsg = '';
    const [allBooks, loadedFolders] = await Promise.all([
      noteStore.listNotebooks(),
      folderStore.listFolders()
    ]);
    folders = loadedFolders;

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
    confirmDeleteDocId = null;
    const matching =
      folderFilter === 'all'
        ? pages
        : folderFilter === 'root'
          ? pages.filter((p) => !p.folder_id)
          : pages.filter((p) => p.folder_id === folderFilter);
    selectedPageId = matching[0]?.id ?? pages[0]?.id ?? null;
  }

  function selectFolderFilter(filter: string) {
    folderFilter = filter;
    editingFolderId = null;
    confirmDeleteFolderId = null;
    const nextVisible =
      filter === 'all'
        ? pages
        : filter === 'root'
          ? pages.filter((p) => !p.folder_id)
          : pages.filter((p) => p.folder_id === filter);
    if (!nextVisible.some((p) => p.id === selectedPageId)) {
      selectedPageId = nextVisible[0]?.id ?? null;
    }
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

  async function handleAddFolder(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';
    if (!newFolderName.trim()) return;
    try {
      const parentId = newFolderInSelected && activeFolder ? activeFolder.id : null;
      const created = await folderStore.createFolder({
        name: newFolderName.trim(),
        parent_folder_id: parentId,
        color: '#805ad5'
      });
      folders = [...folders, created];
      newFolderName = '';
      folderFilter = created.id;
      statusMsg = `Dossier « ${created.name} » créé`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur création dossier';
    }
  }

  function openFolderEdit(folder: Folder) {
    if (editingFolderId === folder.id) {
      editingFolderId = null;
      confirmDeleteFolderId = null;
      return;
    }
    editingFolderId = folder.id;
    renameFolderValue = folder.name;
    moveFolderTarget = folder.parent_folder_id ?? '';
    confirmDeleteFolderId = null;
    errorMsg = '';
  }

  async function handleUpdateFolder(e: SubmitEvent) {
    e.preventDefault();
    if (!editingFolderId) return;
    errorMsg = '';
    const trimmed = renameFolderValue.trim();
    if (!trimmed) {
      errorMsg = 'Le nom du dossier ne peut pas être vide.';
      return;
    }
    const nextParent = moveFolderTarget === '' ? null : moveFolderTarget;
    try {
      const updated = await folderStore.updateFolder(editingFolderId, {
        name: trimmed,
        parent_folder_id: nextParent
      });
      folders = folders.map((f) => (f.id === updated.id ? updated : f));
      editingFolderId = null;
      statusMsg = `Dossier « ${updated.name} » mis à jour`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur mise à jour dossier';
    }
  }

  async function handleDeleteFolder(folderId: string) {
    errorMsg = '';
    try {
      const target = folders.find((f) => f.id === folderId);
      await folderStore.deleteFolder(folderId);
      folders = folders
        .filter((f) => f.id !== folderId)
        .map((f) => (f.parent_folder_id === folderId ? { ...f, parent_folder_id: null } : f));
      pages = pages.map((p) => (p.folder_id === folderId ? { ...p, folder_id: null } : p));
      if (folderFilter === folderId) folderFilter = 'all';
      editingFolderId = null;
      confirmDeleteFolderId = null;
      statusMsg = `Dossier « ${target?.name ?? ''} » supprimé (contenu replacé à la racine)`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur suppression dossier';
    }
  }

  async function handleAddDoc(e: SubmitEvent) {
    e.preventDefault();
    if (!selectedSectionId || !newDocTitle.trim()) return;
    const targetFolderId = activeFolder ? activeFolder.id : null;
    const created = await noteStore.createPage({
      section_id: selectedSectionId,
      folder_id: targetFolderId,
      title: newDocTitle.trim(),
      kind: 'doc',
      content_md: `# ${newDocTitle.trim()}\n\n## Contexte\n\n## Procédure\n`
    });
    pages = [...pages, created];
    newDocTitle = '';
    selectedPageId = created.id;
    statusMsg = `Document « ${created.title} » créé`;
  }

  async function handleMoveDocToFolder(page: Page, nextFolderValue: string) {
    errorMsg = '';
    const nextFolderId = nextFolderValue === '' ? null : nextFolderValue;
    try {
      const updated = await noteStore.updatePage(page.id, { folder_id: nextFolderId });
      pages = pages.map((p) => (p.id === updated.id ? updated : p));
      statusMsg = `Document déplacé vers : ${folderPathById(updated.folder_id)}`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur déplacement document';
    }
  }

  async function handleMoveDocToSection(page: Page, nextSectionId: string) {
    if (!nextSectionId || nextSectionId === page.section_id) return;
    errorMsg = '';
    try {
      await noteStore.updatePage(page.id, { section_id: nextSectionId });
      pages = pages.filter((p) => p.id !== page.id);
      selectedPageId = visiblePages.find((p) => p.id !== page.id)?.id ?? null;
      const targetSec = sections.find((s) => s.id === nextSectionId);
      statusMsg = `Document déplacé dans le domaine « ${targetSec?.title ?? ''} »`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur déplacement de domaine';
    }
  }

  async function handleDeleteDoc(page: Page) {
    errorMsg = '';
    try {
      await noteStore.deletePage(page.id);
      pages = pages.filter((p) => p.id !== page.id);
      confirmDeleteDocId = null;
      selectedPageId = visiblePages[0]?.id ?? pages[0]?.id ?? null;
      statusMsg = `Document « ${page.title} » supprimé`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur suppression document';
    }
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
      <h1 style="margin: 0; font-size: 1.5rem;">Base Documentaire & Dossiers</h1>
      <p style="margin: 0.2rem 0 0; color: var(--rt-muted); font-size: 0.88rem;">
        Organisez vos documents en dossiers hiérarchiques. Utilisez <kbd>⌘K</kbd> / <kbd>Ctrl+K</kbd> pour rechercher partout.
      </p>
    </div>
    <div style="display: flex; flex-wrap: wrap; gap: 0.45rem;">
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (hideNavCol = !hideNavCol)}>
        {hideNavCol ? '▶ Dossiers & Docs' : '◀ Dossiers & Docs'}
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

  {#if errorMsg}
    <div class="rt-alert-error" role="alert">
      {errorMsg}
    </div>
  {/if}

  <div
    class="docs-layout"
    style="grid-template-columns: {hideNavCol ? '' : '290px '}1fr{hideTocCol ? '' : ' 220px'};"
  >
    {#if !hideNavCol}
    <!-- Colonne gauche : Domaines, Dossiers hiérarchiques et Documents -->
    <aside class="rt-card" style="display: flex; flex-direction: column; gap: 0.75rem; padding: 0.9rem;">
      <!-- Domaines / Sections -->
      <div style="display: flex; flex-direction: column; gap: 0.35rem;">
        <h2 style="margin: 0; font-size: 0.92rem;">Domaines / Sections</h2>
        <div style="display: flex; flex-direction: column; gap: 0.2rem;">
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
      </div>

      <hr style="border-color: var(--rt-border); margin: 0.1rem 0;" />

      <!-- Arborescence des Dossiers -->
      <div style="display: flex; flex-direction: column; gap: 0.35rem;">
        <h2 style="margin: 0; font-size: 0.92rem;">Dossiers</h2>

        <div style="display: flex; flex-direction: column; gap: 0.18rem;">
          <button
            type="button"
            class="doc-nav-btn doc-nav-row"
            class:active={folderFilter === 'all'}
            onclick={() => selectFolderFilter('all')}
          >
            <span>📁 Tous les documents</span>
            <span class="rt-count">{pages.length}</span>
          </button>
          <button
            type="button"
            class="doc-nav-btn doc-nav-row"
            class:active={folderFilter === 'root'}
            onclick={() => selectFolderFilter('root')}
          >
            <span>📄 Sans dossier</span>
            <span class="rt-count">{countDocsInFolder(null)}</span>
          </button>

          {#each folderTree as node (node.folder.id)}
            <div class="folder-item-wrap">
              <div style="display: flex; align-items: center; gap: 0.25rem;">
                <button
                  type="button"
                  class="doc-nav-btn doc-nav-row"
                  class:active={folderFilter === node.folder.id}
                  style="padding-left: {0.55 + node.depth * 0.85}rem; flex: 1;"
                  onclick={() => selectFolderFilter(node.folder.id)}
                  title={node.pathLabel}
                >
                  <span style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
                    📂 {node.folder.name}
                  </span>
                  <span class="rt-count">{countDocsInFolder(node.folder.id)}</span>
                </button>
                <button
                  type="button"
                  class="icon-mini-btn"
                  title="Renommer, déplacer ou supprimer ce dossier"
                  aria-label="Gérer le dossier {node.folder.name}"
                  onclick={() => openFolderEdit(node.folder)}
                >
                  ⚙
                </button>
              </div>

              {#if editingFolderId === node.folder.id}
                <form onsubmit={handleUpdateFolder} class="folder-edit-box">
                  <label class="mini-label">
                    Renommer
                    <input
                      class="uk-input uk-form-small"
                      type="text"
                      bind:value={renameFolderValue}
                      aria-label="Nouveau nom du dossier"
                    />
                  </label>

                  <label class="mini-label">
                    Déplacer dans
                    <select class="uk-select uk-form-small" bind:value={moveFolderTarget} aria-label="Dossier parent">
                      <option value="">Racine (aucun parent)</option>
                      {#each folderTree as candidate (candidate.folder.id)}
                        {#if !wouldCreateFolderCycle(folders, node.folder.id, candidate.folder.id)}
                          <option value={candidate.folder.id}>{candidate.pathLabel}</option>
                        {/if}
                      {/each}
                    </select>
                  </label>

                  <div style="display: flex; flex-wrap: wrap; gap: 0.3rem; justify-content: space-between; margin-top: 0.2rem;">
                    <button type="submit" class="uk-button uk-button-primary uk-button-small">Enregistrer</button>
                    {#if confirmDeleteFolderId === node.folder.id}
                      <button
                        type="button"
                        class="uk-button uk-button-danger uk-button-small"
                        onclick={() => handleDeleteFolder(node.folder.id)}
                      >
                        Confirmer
                      </button>
                    {:else}
                      <button
                        type="button"
                        class="uk-button uk-button-default uk-button-small"
                        onclick={() => (confirmDeleteFolderId = node.folder.id)}
                      >
                        Supprimer
                      </button>
                    {/if}
                  </div>
                </form>
              {/if}
            </div>
          {/each}
        </div>

        <form onsubmit={handleAddFolder} style="display: flex; flex-direction: column; gap: 0.3rem; margin-top: 0.25rem;">
          <div style="display: flex; gap: 0.35rem;">
            <input
              class="uk-input uk-form-small"
              type="text"
              placeholder="+ Nouveau dossier"
              bind:value={newFolderName}
            />
            <button class="uk-button uk-button-default uk-button-small" type="submit">+</button>
          </div>
          {#if activeFolder}
            <label style="font-size: 0.78rem; color: var(--rt-muted); display: flex; align-items: center; gap: 0.35rem; cursor: pointer;">
              <input class="uk-checkbox" type="checkbox" bind:checked={newFolderInSelected} />
              Créer dans « {activeFolder.name} »
            </label>
          {/if}
        </form>
      </div>

      <hr style="border-color: var(--rt-border); margin: 0.1rem 0;" />

      <!-- Documents filtrés -->
      <div style="display: flex; flex-direction: column; gap: 0.35rem; flex: 1;">
        <h2 style="margin: 0; font-size: 0.92rem;">
          Documents ({visiblePages.length})
        </h2>
        <div style="display: flex; flex-direction: column; gap: 0.2rem;">
          {#if visiblePages.length === 0}
            <p style="margin: 0.2rem 0; font-size: 0.8rem; color: var(--rt-muted);">
              Aucun document dans cette vue.
            </p>
          {:else}
            {#each visiblePages as p (p.id)}
              <button
                type="button"
                class="doc-nav-btn"
                class:active={p.id === selectedPageId}
                onclick={() => {
                  selectedPageId = p.id;
                  confirmDeleteDocId = null;
                }}
              >
                <div style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">{p.title}</div>
                {#if folderFilter === 'all' && p.folder_id}
                  <div style="font-size: 0.72rem; color: var(--rt-muted); font-weight: 400;">
                    📂 {folderPathById(p.folder_id)}
                  </div>
                {/if}
              </button>
            {/each}
          {/if}
        </div>

        <form onsubmit={handleAddDoc} style="display: flex; gap: 0.35rem; margin-top: auto; padding-top: 0.4rem;">
          <input
            class="uk-input uk-form-small"
            type="text"
            placeholder={activeFolder ? `+ Doc dans ${activeFolder.name}` : '+ Nouveau doc'}
            bind:value={newDocTitle}
          />
          <button class="uk-button uk-button-primary uk-button-small" type="submit">+</button>
        </form>
      </div>
    </aside>
    {/if}

    <!-- Colonne centrale : Éditeur hybride + actions Renommer / Déplacer / Supprimer -->
    <div style="display: flex; flex-direction: column; gap: 0.75rem; min-width: 0;">
      {#if selectedPage}
        <div class="rt-card doc-actions-bar">
          <div style="display: flex; gap: 0.5rem; align-items: center; flex: 1; min-width: 220px;">
            <input
              class="uk-input"
              type="text"
              value={selectedPage.title}
              oninput={(e) => {
                const next = (e.currentTarget as HTMLInputElement).value;
                pages = pages.map((p) => (p.id === selectedPage.id ? { ...p, title: next } : p));
                scheduleSave(selectedPage.id, next, selectedPage.content_md);
              }}
              style="font-size: 1.15rem; font-weight: 700;"
              aria-label="Renommer le document"
              title="Modifiez ce champ pour renommer le document"
            />
          </div>

          <div style="display: flex; flex-wrap: wrap; gap: 0.45rem; align-items: center;">
            <label class="inline-select-label">
              <span>Dossier :</span>
              <select
                class="uk-select uk-form-small"
                value={selectedPage.folder_id ?? ''}
                onchange={(e) => handleMoveDocToFolder(selectedPage, (e.currentTarget as HTMLSelectElement).value)}
                aria-label="Déplacer le document dans un dossier"
              >
                <option value="">Sans dossier (racine)</option>
                {#each folderTree as node (node.folder.id)}
                  <option value={node.folder.id}>{node.pathLabel}</option>
                {/each}
              </select>
            </label>

            {#if sections.length > 1}
              <label class="inline-select-label">
                <span>Domaine :</span>
                <select
                  class="uk-select uk-form-small"
                  value={selectedPage.section_id}
                  onchange={(e) => handleMoveDocToSection(selectedPage, (e.currentTarget as HTMLSelectElement).value)}
                  aria-label="Déplacer le document dans un autre domaine"
                >
                  {#each sections as sec (sec.id)}
                    <option value={sec.id}>{sec.title}</option>
                  {/each}
                </select>
              </label>
            {/if}

            {#if confirmDeleteDocId === selectedPage.id}
              <button
                type="button"
                class="uk-button uk-button-danger uk-button-small"
                onclick={() => handleDeleteDoc(selectedPage)}
              >
                Confirmer suppression
              </button>
              <button
                type="button"
                class="uk-button uk-button-default uk-button-small"
                onclick={() => (confirmDeleteDocId = null)}
              >
                Annuler
              </button>
            {:else}
              <button
                type="button"
                class="uk-button uk-button-default uk-button-small"
                onclick={() => (confirmDeleteDocId = selectedPage.id)}
                title="Supprimer ce document"
              >
                Supprimer doc
              </button>
            {/if}
          </div>
        </div>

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
    grid-template-columns: 290px 1fr 220px;
    gap: 1rem;
    min-height: calc(100vh - 7rem);
  }

  .doc-nav-btn {
    width: 100%;
    text-align: left;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 0.42rem 0.55rem;
    color: var(--rt-text);
    cursor: pointer;
    font-size: 0.86rem;
  }

  .doc-nav-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.4rem;
  }

  .doc-nav-btn:hover,
  .doc-nav-btn.active {
    background: var(--rt-surface-alt);
    border-color: var(--rt-accent);
    color: var(--rt-heading);
    font-weight: 600;
  }

  .rt-count {
    font-size: 0.72rem;
    color: var(--rt-muted);
    background: var(--rt-surface-alt);
    border: 1px solid var(--rt-border);
    border-radius: 999px;
    padding: 0.05rem 0.4rem;
    flex-shrink: 0;
  }

  .icon-mini-btn {
    background: transparent;
    border: 1px solid var(--rt-border);
    border-radius: 6px;
    color: var(--rt-muted);
    cursor: pointer;
    padding: 0.25rem 0.42rem;
    font-size: 0.78rem;
  }

  .icon-mini-btn:hover {
    color: var(--rt-heading);
    border-color: var(--rt-accent);
  }

  .folder-item-wrap {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .folder-edit-box {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding: 0.55rem;
    background: var(--rt-surface-alt);
    border: 1px solid var(--rt-border);
    border-radius: 6px;
  }

  .mini-label {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    font-size: 0.75rem;
    color: var(--rt-muted);
  }

  .doc-actions-bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.65rem;
    align-items: center;
    justify-content: space-between;
    padding: 0.65rem 0.85rem;
  }

  .inline-select-label {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    font-size: 0.8rem;
    color: var(--rt-muted);
  }

  .inline-select-label select {
    max-width: 190px;
  }

  .rt-alert-error {
    padding: 0.6rem 0.85rem;
    border-radius: 6px;
    background: color-mix(in srgb, #f0506e 15%, var(--rt-surface));
    border: 1px solid #f0506e;
    color: var(--rt-heading);
    font-size: 0.86rem;
  }
</style>
