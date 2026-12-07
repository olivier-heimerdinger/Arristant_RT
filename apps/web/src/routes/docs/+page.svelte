<script lang="ts">
  import { onMount } from 'svelte';
  import HybridEditor from '$lib/components/HybridEditor.svelte';
  import PdfImportModal from '$lib/components/PdfImportModal.svelte';
  import {
    exportAsPdf,
    exportProjectAsPdf,
    exportTicketAsPdf
  } from '$lib/editor/export';
  import {
    FilesRepositoryFacade,
    formatFileSize,
    getFileDownloadUrl,
    readFileAsBase64
  } from '$lib/files/store';
  import {
    FoldersRepositoryFacade,
    flattenFolderTree,
    wouldCreateFolderCycle
  } from '$lib/folders/store';
  import { NotesRepositoryFacade } from '$lib/notes/store';
  import {
    buildPointerMarkdown,
    fileToPointer,
    projectToPointer,
    ticketToPointer
  } from '$lib/pointers/pointers';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import {
    createTransportClient,
    type Folder,
    type Notebook,
    type Page,
    type Project,
    type Section,
    type StoredFile,
    type Ticket
  } from '$lib/transport/client';

  const transport = createTransportClient();
  const noteStore = new NotesRepositoryFacade(transport);
  const folderStore = new FoldersRepositoryFacade(transport);
  const fileStore = new FilesRepositoryFacade(transport);
  const ticketStore = new TicketsRepositoryFacade(transport);

  type ResourceTab = 'docs' | 'files' | 'tickets' | 'projects';

  let docBooks = $state<Notebook[]>([]);
  let sections = $state<Section[]>([]);
  let pages = $state<Page[]>([]);
  let folders = $state<Folder[]>([]);
  let files = $state<StoredFile[]>([]);
  let projects = $state<Project[]>([]);
  let allTickets = $state<Ticket[]>([]);

  let activeTab = $state<ResourceTab>('docs');
  let selectedBookId = $state<string | null>(null);
  let selectedSectionId = $state<string | null>(null);
  let selectedPageId = $state<string | null>(null);
  let editingProjectId = $state<string | null>(null);

  /** 'all' | 'root' | folderId */
  let folderFilter = $state<string>('all');

  let newDocTitle = $state('');
  let newSectionTitle = $state('');
  let newFolderName = $state('');
  let newFolderInSelected = $state(false);
  let uploadFileInput = $state<HTMLInputElement | null>(null);
  let uploading = $state(false);

  // Édition de dossier sélectionné
  let editingFolderId = $state<string | null>(null);
  let renameFolderValue = $state('');
  let moveFolderTarget = $state<string>('');
  let confirmDeleteFolderId = $state<string | null>(null);

  // Actions document / fichier / import PDF
  let confirmDeleteDocId = $state<string | null>(null);
  let confirmDeleteFileId = $state<string | null>(null);
  let showPdfImporter = $state(false);

  let statusMsg = $state('');
  let errorMsg = $state('');
  let hideNavCol = $state(false);
  let hideTocCol = $state(false);
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let projectSaveTimer: ReturnType<typeof setTimeout> | null = null;

  let folderTree = $derived(flattenFolderTree(folders));
  let activeFolder = $derived(
    folderFilter !== 'all' && folderFilter !== 'root'
      ? folders.find((f) => f.id === folderFilter) ?? null
      : null
  );

  function matchesFolder(itemFolderId: string | null | undefined): boolean {
    if (folderFilter === 'all') return true;
    if (folderFilter === 'root') return !itemFolderId;
    return itemFolderId === folderFilter;
  }

  let visiblePages = $derived(pages.filter((p) => matchesFolder(p.folder_id)));
  let visibleFiles = $derived(files.filter((f) => matchesFolder(f.folder_id)));
  let visibleTickets = $derived(allTickets.filter((t) => matchesFolder(t.folder_id)));
  let visibleProjects = $derived(projects.filter((p) => matchesFolder(p.folder_id)));

  let selectedPage = $derived(pages.find((p) => p.id === selectedPageId) ?? null);
  let editingProject = $derived(projects.find((p) => p.id === editingProjectId) ?? null);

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

  function countItemsInFolder(folderId: string | null): number {
    const match = (fid: string | null | undefined) => (folderId === null ? !fid : fid === folderId);
    return (
      pages.filter((p) => match(p.folder_id)).length +
      files.filter((f) => match(f.folder_id)).length +
      allTickets.filter((t) => match(t.folder_id)).length +
      projects.filter((p) => match(p.folder_id)).length
    );
  }

  function folderPathById(folderId: string | null | undefined): string {
    if (!folderId) return 'Sans dossier (racine)';
    return folderTree.find((n) => n.folder.id === folderId)?.pathLabel ?? 'Dossier';
  }

  async function initDocs() {
    errorMsg = '';
    const [allBooks, loadedFolders, loadedFiles, loadedProjects] = await Promise.all([
      noteStore.listNotebooks(),
      folderStore.listFolders(),
      fileStore.listFiles(),
      ticketStore.listProjects()
    ]);
    folders = loadedFolders;
    files = loadedFiles;
    projects = loadedProjects;

    const ticketLists = await Promise.all(
      loadedProjects.map((pr) => ticketStore.listTickets(pr.id).catch(() => [] as Ticket[]))
    );
    allTickets = ticketLists.flat();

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

    // Deep-link ?doc=<pageId>
    const reqDoc =
      typeof window !== 'undefined' ? new URLSearchParams(window.location.search).get('doc') : null;
    if (reqDoc) {
      for (const sec of sections) {
        const secPages = await noteStore.listPages(sec.id);
        if (secPages.some((p) => p.id === reqDoc)) {
          selectedSectionId = sec.id;
          pages = secPages;
          selectedPageId = reqDoc;
          activeTab = 'docs';
          break;
        }
      }
    }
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
    const matching = pages.filter((p) => matchesFolder(p.folder_id));
    selectedPageId = matching[0]?.id ?? pages[0]?.id ?? null;
  }

  function selectFolderFilter(filter: string) {
    folderFilter = filter;
    editingFolderId = null;
    confirmDeleteFolderId = null;
    const nextVisible = pages.filter((p) =>
      filter === 'all' ? true : filter === 'root' ? !p.folder_id : p.folder_id === filter
    );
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
      files = files.map((f) => (f.folder_id === folderId ? { ...f, folder_id: null } : f));
      allTickets = allTickets.map((t) => (t.folder_id === folderId ? { ...t, folder_id: null } : t));
      projects = projects.map((p) => (p.folder_id === folderId ? { ...p, folder_id: null } : p));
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
    activeTab = 'docs';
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

  // --- Fichiers dans les dossiers ---
  async function handleUploadFiles(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const selected = input.files;
    if (!selected || selected.length === 0) return;
    uploading = true;
    errorMsg = '';
    const targetFolderId = activeFolder ? activeFolder.id : null;
    try {
      for (const file of Array.from(selected)) {
        const { base64, dataUrl } = await readFileAsBase64(file);
        const created = await fileStore.uploadFile(
          {
            filename: file.name,
            mime_type: file.type || 'application/octet-stream',
            data_base64: base64,
            folder_id: targetFolderId
          },
          dataUrl
        );
        files = [created, ...files];
      }
      statusMsg = `${selected.length} fichier(s) enregistré(s)${activeFolder ? ` dans « ${activeFolder.name} »` : ''}`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur lors du téléversement';
    } finally {
      uploading = false;
      input.value = '';
    }
  }

  async function handleMoveFileToFolder(file: StoredFile, nextFolderValue: string) {
    errorMsg = '';
    const nextFolderId = nextFolderValue === '' ? null : nextFolderValue;
    try {
      const updated = await fileStore.updateFile(file.id, { folder_id: nextFolderId });
      files = files.map((f) => (f.id === updated.id ? updated : f));
      statusMsg = `Fichier « ${updated.filename} » déplacé vers : ${folderPathById(updated.folder_id)}`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur déplacement fichier';
    }
  }

  async function handleDeleteFile(file: StoredFile) {
    errorMsg = '';
    try {
      await fileStore.deleteFile(file.id);
      files = files.filter((f) => f.id !== file.id);
      confirmDeleteFileId = null;
      statusMsg = `Fichier « ${file.filename} » supprimé`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur suppression fichier';
    }
  }

  // --- Tickets & Projets dans les dossiers ---
  async function handleMoveTicketToFolder(ticket: Ticket, nextFolderValue: string) {
    errorMsg = '';
    const nextFolderId = nextFolderValue === '' ? null : nextFolderValue;
    try {
      const updated = await ticketStore.updateTicket(ticket.id, { folder_id: nextFolderId });
      allTickets = allTickets.map((t) => (t.id === updated.id ? updated : t));
      statusMsg = `Ticket ${updated.code} classé dans : ${folderPathById(updated.folder_id)}`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur classement ticket';
    }
  }

  async function handleMoveProjectToFolder(project: Project, nextFolderValue: string) {
    errorMsg = '';
    const nextFolderId = nextFolderValue === '' ? null : nextFolderValue;
    try {
      const updated = await ticketStore.updateProject(project.id, { folder_id: nextFolderId });
      projects = projects.map((p) => (p.id === updated.id ? updated : p));
      statusMsg = `Projet ${updated.key} classé dans : ${folderPathById(updated.folder_id)}`;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'Erreur classement projet';
    }
  }

  function scheduleProjectSave(projectId: string, description: string) {
    statusMsg = 'Enregistrement projet…';
    if (projectSaveTimer) clearTimeout(projectSaveTimer);
    projectSaveTimer = setTimeout(async () => {
      try {
        const updated = await ticketStore.updateProject(projectId, { description });
        projects = projects.map((p) => (p.id === updated.id ? updated : p));
        statusMsg = `Projet ${updated.key} sauvegardé`;
      } catch (err) {
        errorMsg = err instanceof Error ? err.message : 'Erreur sauvegarde projet';
      }
    }, 650);
  }

  async function copyPointer(markdown: string, label: string) {
    try {
      await navigator.clipboard.writeText(markdown);
      statusMsg = `Pointeur « ${label} » copié dans le presse-papiers`;
    } catch {
      statusMsg = `Pointeur : ${markdown}`;
    }
  }

  function insertPointerIntoSelectedDoc(markdown: string, label: string) {
    if (!selectedPage) {
      void copyPointer(markdown, label);
      return;
    }
    const nextContent = `${selectedPage.content_md}${selectedPage.content_md.endsWith('\n') || !selectedPage.content_md ? '' : '\n'}- ${markdown}\n`;
    pages = pages.map((p) => (p.id === selectedPage.id ? { ...p, content_md: nextContent } : p));
    scheduleSave(selectedPage.id, selectedPage.title, nextContent);
    activeTab = 'docs';
    statusMsg = `Pointeur « ${label} » ajouté dans « ${selectedPage.title} »`;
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

  async function handlePdfCreateDoc(title: string, markdown: string) {
    if (!selectedSectionId) return;
    const created = await noteStore.createPage({
      section_id: selectedSectionId,
      folder_id: activeFolder ? activeFolder.id : null,
      title,
      kind: 'doc',
      content_md: markdown
    });
    pages = [...pages, created];
    selectedPageId = created.id;
    activeTab = 'docs';
    statusMsg = `Document « ${created.title} » généré depuis PDF`;
  }

  async function handlePdfCreateTicket(projectId: string, title: string, markdown: string) {
    const created = await ticketStore.createTicket({
      project_id: projectId,
      folder_id: activeFolder ? activeFolder.id : null,
      title,
      description_md: markdown
    });
    allTickets = [created, ...allTickets];
    activeTab = 'tickets';
    statusMsg = `Ticket ${created.code} généré depuis PDF`;
  }

  async function handlePdfCreateProject(key: string, name: string, description: string) {
    const created = await transport.createProject({
      key,
      name,
      description,
      folder_id: activeFolder ? activeFolder.id : null
    });
    projects = [created, ...projects];
    activeTab = 'projects';
    editingProjectId = created.id;
    statusMsg = `Projet ${created.key} généré depuis PDF`;
  }

  onMount(() => {
    void initDocs();
  });
</script>

<section style="display: flex; flex-direction: column; gap: 1rem;">
  <header style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.75rem;">
    <div>
      <h1 style="margin: 0; font-size: 1.5rem;">Base Documentaire, Dossiers & Fichiers</h1>
      <p style="margin: 0.2rem 0 0; color: var(--rt-muted); font-size: 0.88rem;">
        Classez vos Docs, Fichiers, Tickets et Projets dans des dossiers et pointez-les entre eux via <code>📌 Pointer</code>.
      </p>
    </div>
    <div style="display: flex; flex-wrap: wrap; gap: 0.45rem;">
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (hideNavCol = !hideNavCol)}>
        {hideNavCol ? '▶ Dossiers & Docs' : '◀ Dossiers & Docs'}
      </button>
      {#if activeTab === 'docs'}
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (hideTocCol = !hideTocCol)}>
          {hideTocCol ? '◀ Sommaire' : 'Sommaire ▶'}
        </button>
      {/if}
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={triggerReindex}>
        Réindexer Meilisearch
      </button>
      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        onclick={() => (showPdfImporter = !showPdfImporter)}
      >
        📥 Importer PDF
      </button>
      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        disabled={!selectedPage}
        onclick={() => selectedPage && exportAsPdf(selectedPage.title, selectedPage.content_md)}
      >
        Exporter PDF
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

  {#if showPdfImporter}
    <PdfImportModal
      {projects}
      activeFolderName={activeFolder?.name ?? null}
      onCreateDoc={handlePdfCreateDoc}
      onCreateTicket={handlePdfCreateTicket}
      onCreateProject={handlePdfCreateProject}
      onclose={() => (showPdfImporter = false)}
    />
  {/if}

  <div
    class="docs-layout"
    style="grid-template-columns: {hideNavCol ? '' : '290px '}1fr{activeTab === 'docs' && !hideTocCol ? ' 220px' : ''};"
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
            <span>📁 Tout voir</span>
            <span class="rt-count">{pages.length + files.length + allTickets.length + projects.length}</span>
          </button>
          <button
            type="button"
            class="doc-nav-btn doc-nav-row"
            class:active={folderFilter === 'root'}
            onclick={() => selectFolderFilter('root')}
          >
            <span>📄 Sans dossier</span>
            <span class="rt-count">{countItemsInFolder(null)}</span>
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
                  <span class="rt-count">{countItemsInFolder(node.folder.id)}</span>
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
                class:active={activeTab === 'docs' && p.id === selectedPageId}
                onclick={() => {
                  selectedPageId = p.id;
                  activeTab = 'docs';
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

    <!-- Colonne centrale : Onglets Ressources du dossier (Docs / Fichiers / Tickets / Projets) -->
    <div style="display: flex; flex-direction: column; gap: 0.75rem; min-width: 0;">
      <div class="rt-card resource-tabs-bar">
        <div style="display: flex; flex-wrap: wrap; gap: 0.35rem;">
          <button
            type="button"
            class="uk-button uk-button-small"
            class:uk-button-primary={activeTab === 'docs'}
            class:uk-button-default={activeTab !== 'docs'}
            onclick={() => (activeTab = 'docs')}
          >
            📄 Documents ({visiblePages.length})
          </button>
          <button
            type="button"
            class="uk-button uk-button-small"
            class:uk-button-primary={activeTab === 'files'}
            class:uk-button-default={activeTab !== 'files'}
            onclick={() => (activeTab = 'files')}
          >
            📎 Fichiers ({visibleFiles.length})
          </button>
          <button
            type="button"
            class="uk-button uk-button-small"
            class:uk-button-primary={activeTab === 'tickets'}
            class:uk-button-default={activeTab !== 'tickets'}
            onclick={() => (activeTab = 'tickets')}
          >
            🎫 Tickets ({visibleTickets.length})
          </button>
          <button
            type="button"
            class="uk-button uk-button-small"
            class:uk-button-primary={activeTab === 'projects'}
            class:uk-button-default={activeTab !== 'projects'}
            onclick={() => (activeTab = 'projects')}
          >
            📦 Projets ({visibleProjects.length})
          </button>
        </div>

        {#if statusMsg}
          <span style="font-size: 0.8rem; color: var(--rt-muted);">{statusMsg}</span>
        {/if}
      </div>

      {#if activeTab === 'docs'}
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

      {:else if activeTab === 'files'}
        <!-- Onglet Fichiers : envoyer, lister, déplacer dans un dossier, télécharger, pointer -->
        <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.85rem;">
          <div style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.5rem;">
            <div>
              <h2 style="margin: 0; font-size: 1.05rem;">
                📎 Fichiers {activeFolder ? `dans « ${activeFolder.name} »` : folderFilter === 'root' ? '(Sans dossier)' : '(Tous)'}
              </h2>
              <p style="margin: 0.15rem 0 0; font-size: 0.82rem; color: var(--rt-muted);">
                Téléversez tout type de fichier (PDF, ZIP, CSV, images, docs…) puis pointez-le dans vos Docs, Tickets ou Projets.
              </p>
            </div>
            <div>
              <button
                type="button"
                class="uk-button uk-button-primary uk-button-small"
                disabled={uploading}
                onclick={() => uploadFileInput?.click()}
              >
                {uploading ? 'Envoi…' : '+ Envoyer un fichier'}
              </button>
              <input
                bind:this={uploadFileInput}
                type="file"
                multiple
                style="display: none;"
                onchange={handleUploadFiles}
              />
            </div>
          </div>

          {#if visibleFiles.length === 0}
            <p style="color: var(--rt-muted); font-size: 0.88rem; margin: 0;">
              Aucun fichier dans cette vue. Cliquez sur <strong>+ Envoyer un fichier</strong> pour commencer.
            </p>
          {:else}
            <div class="resource-list">
              {#each visibleFiles as file (file.id)}
                {@const ptr = buildPointerMarkdown(fileToPointer(file))}
                <div class="resource-row">
                  <div style="min-width: 0; flex: 1;">
                    <a
                      href={getFileDownloadUrl(file)}
                      target="_blank"
                      rel="noopener noreferrer"
                      style="font-weight: 600; word-break: break-word;"
                    >
                      📎 {file.filename}
                    </a>
                    <div style="font-size: 0.76rem; color: var(--rt-muted);">
                      {formatFileSize(file.size_bytes)} • {file.mime_type} • 📂 {folderPathById(file.folder_id)}
                    </div>
                  </div>

                  <div style="display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;">
                    <select
                      class="uk-select uk-form-small"
                      style="max-width: 170px;"
                      value={file.folder_id ?? ''}
                      aria-label="Dossier du fichier {file.filename}"
                      onchange={(e) => handleMoveFileToFolder(file, (e.currentTarget as HTMLSelectElement).value)}
                    >
                      <option value="">Sans dossier</option>
                      {#each folderTree as node (node.folder.id)}
                        <option value={node.folder.id}>{node.pathLabel}</option>
                      {/each}
                    </select>

                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => insertPointerIntoSelectedDoc(ptr, file.filename)}
                      title="Insérer un lien cliquable vers ce fichier dans le document actif"
                    >
                      📌 Dans doc
                    </button>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => copyPointer(ptr, file.filename)}
                      title="Copier le pointeur Markdown pour le coller dans un doc, ticket ou projet"
                    >
                      Copier lien
                    </button>

                    {#if confirmDeleteFileId === file.id}
                      <button
                        type="button"
                        class="uk-button uk-button-danger uk-button-small"
                        onclick={() => handleDeleteFile(file)}
                      >
                        Confirmer
                      </button>
                    {:else}
                      <button
                        type="button"
                        class="uk-button uk-button-default uk-button-small"
                        onclick={() => (confirmDeleteFileId = file.id)}
                      >
                        Supprimer
                      </button>
                    {/if}
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>

      {:else if activeTab === 'tickets'}
        <!-- Onglet Tickets : lister, ranger dans un dossier, pointer dans docs/tickets/projets -->
        <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.85rem;">
          <div>
            <h2 style="margin: 0; font-size: 1.05rem;">
              🎫 Tickets {activeFolder ? `dans « ${activeFolder.name} »` : folderFilter === 'root' ? '(Sans dossier)' : '(Tous)'}
            </h2>
            <p style="margin: 0.15rem 0 0; font-size: 0.82rem; color: var(--rt-muted);">
              Classez vos tickets dans des dossiers et copiez ou insérez leurs pointeurs dans vos docs, tickets ou projets.
            </p>
          </div>

          {#if visibleTickets.length === 0}
            <p style="color: var(--rt-muted); font-size: 0.88rem; margin: 0;">
              Aucun ticket dans ce dossier. Sélectionnez <strong>Tout voir</strong> pour classer des tickets existants.
            </p>
          {:else}
            <div class="resource-list">
              {#each visibleTickets as ticket (ticket.id)}
                {@const ptr = buildPointerMarkdown(ticketToPointer(ticket))}
                <div class="resource-row">
                  <div style="min-width: 0; flex: 1;">
                    <a
                      href={`/kanban?project=${encodeURIComponent(ticket.project_id)}&ticket=${encodeURIComponent(ticket.id)}`}
                      style="font-weight: 600;"
                    >
                      <code>{ticket.code}</code> — {ticket.title}
                    </a>
                    <div style="font-size: 0.76rem; color: var(--rt-muted);">
                      {ticket.ticket_type} • priorité {ticket.priority} • {ticket.progress_percent}% • 📂 {folderPathById(ticket.folder_id)}
                    </div>
                  </div>

                  <div style="display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;">
                    <select
                      class="uk-select uk-form-small"
                      style="max-width: 170px;"
                      value={ticket.folder_id ?? ''}
                      aria-label="Dossier du ticket {ticket.code}"
                      onchange={(e) => handleMoveTicketToFolder(ticket, (e.currentTarget as HTMLSelectElement).value)}
                    >
                      <option value="">Sans dossier</option>
                      {#each folderTree as node (node.folder.id)}
                        <option value={node.folder.id}>{node.pathLabel}</option>
                      {/each}
                    </select>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => insertPointerIntoSelectedDoc(ptr, `${ticket.code} — ${ticket.title}`)}
                    >
                      📌 Dans doc
                    </button>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => exportTicketAsPdf(ticket)}
                      title="Générer un PDF de ce ticket"
                    >
                      PDF
                    </button>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => copyPointer(ptr, ticket.code)}
                    >
                      Copier lien
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>

      {:else if activeTab === 'projects'}
        <!-- Onglet Projets : lister, ranger dans un dossier, éditer description avec pointeurs -->
        <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.85rem;">
          <div>
            <h2 style="margin: 0; font-size: 1.05rem;">
              📦 Projets {activeFolder ? `dans « ${activeFolder.name} »` : folderFilter === 'root' ? '(Sans dossier)' : '(Tous)'}
            </h2>
            <p style="margin: 0.15rem 0 0; font-size: 0.82rem; color: var(--rt-muted);">
              Classez vos projets dans des dossiers, pointez-les dans vos docs/tickets ou ouvrez leur fiche pour y pointer des ressources.
            </p>
          </div>

          {#if visibleProjects.length === 0}
            <p style="color: var(--rt-muted); font-size: 0.88rem; margin: 0;">
              Aucun projet dans ce dossier. Sélectionnez <strong>Tout voir</strong> pour classer vos projets existants.
            </p>
          {:else}
            <div class="resource-list">
              {#each visibleProjects as project (project.id)}
                {@const ptr = buildPointerMarkdown(projectToPointer(project))}
                <div class="resource-row">
                  <div style="min-width: 0; flex: 1;">
                    <a
                      href={`/kanban?project=${encodeURIComponent(project.id)}`}
                      style="font-weight: 600;"
                    >
                      <code>{project.key}</code> — {project.name}
                    </a>
                    <div style="font-size: 0.76rem; color: var(--rt-muted);">
                      📂 {folderPathById(project.folder_id)}
                    </div>
                  </div>

                  <div style="display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;">
                    <select
                      class="uk-select uk-form-small"
                      style="max-width: 170px;"
                      value={project.folder_id ?? ''}
                      aria-label="Dossier du projet {project.key}"
                      onchange={(e) => handleMoveProjectToFolder(project, (e.currentTarget as HTMLSelectElement).value)}
                    >
                      <option value="">Sans dossier</option>
                      {#each folderTree as node (node.folder.id)}
                        <option value={node.folder.id}>{node.pathLabel}</option>
                      {/each}
                    </select>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => (editingProjectId = editingProjectId === project.id ? null : project.id)}
                    >
                      {editingProjectId === project.id ? 'Fermer fiche' : 'Fiche & Pointeurs'}
                    </button>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => insertPointerIntoSelectedDoc(ptr, `${project.key} — ${project.name}`)}
                    >
                      📌 Dans doc
                    </button>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() =>
                        exportProjectAsPdf(
                          project,
                          allTickets.filter((t) => t.project_id === project.id)
                        )}
                      title="Générer un PDF complet de ce projet et ses tickets"
                    >
                      PDF
                    </button>
                    <button
                      type="button"
                      class="uk-button uk-button-default uk-button-small"
                      onclick={() => copyPointer(ptr, project.key)}
                    >
                      Copier lien
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}

          {#if editingProject}
            <div style="border-top: 1px solid var(--rt-border); padding-top: 0.85rem; display: flex; flex-direction: column; gap: 0.5rem;">
              <h3 style="margin: 0; font-size: 0.98rem;">
                Fiche du projet <code>{editingProject.key}</code> — {editingProject.name}
              </h3>
              <p style="margin: 0; font-size: 0.8rem; color: var(--rt-muted);">
                Utilisez le bouton <strong>📌 Pointer</strong> dans la barre d'outils pour lier des fichiers, docs, tickets ou autres projets.
              </p>
              <HybridEditor
                value={editingProject.description ?? ''}
                exportTitle={`Projet ${editingProject.key} — ${editingProject.name}`}
                statusText={statusMsg}
                onchange={(next) => {
                  projects = projects.map((p) =>
                    p.id === editingProject.id ? { ...p, description: next } : p
                  );
                  scheduleProjectSave(editingProject.id, next);
                }}
              />
            </div>
          {/if}
        </div>
      {/if}
    </div>

    {#if activeTab === 'docs' && !hideTocCol}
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

  .resource-tabs-bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
    justify-content: space-between;
    padding: 0.55rem 0.8rem;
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

  .resource-list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .resource-row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.65rem;
    align-items: center;
    justify-content: space-between;
    padding: 0.65rem 0.75rem;
    background: var(--rt-surface-alt);
    border: 1px solid var(--rt-border);
    border-radius: 6px;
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
