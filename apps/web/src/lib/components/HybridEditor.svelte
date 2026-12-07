<script lang="ts">
  import PointerPicker from '$lib/components/PointerPicker.svelte';
  import { exportAsHtml, exportAsMarkdown, exportAsPdf } from '$lib/editor/export';
  import { htmlToMarkdown, markdownToHtml } from '$lib/editor/markdown';
  import {
    PROGRAM_PRESETS,
    buildProgramMarkdown,
    launchProgram
  } from '$lib/programs/launcher';
  import { isTauriEnvironment, resolveApiBaseUrl } from '$lib/transport/client';

  export type EditorMode = 'wysiwyg' | 'markdown' | 'split';

  interface Props {
    value: string;
    onchange: (nextMarkdown: string) => void;
    onSaveSnapshot?: () => void;
    statusText?: string;
    exportTitle?: string;
  }

  let {
    value,
    onchange,
    onSaveSnapshot,
    statusText = '',
    exportTitle = 'Document Assistant R.T.'
  }: Props = $props();

  let mode = $state<EditorMode>('split');
  let wysiwygEl = $state<HTMLDivElement | null>(null);
  let textareaEl = $state<HTMLTextAreaElement | null>(null);
  let fileInputEl = $state<HTMLInputElement | null>(null);

  // Barre rapide d'insertion d'URL, sélecteur de pointeurs & lanceur de programmes
  let showLinkBar = $state(false);
  let showPointerPicker = $state(false);
  let showProgramBar = $state(false);
  let linkLabel = $state('');
  let linkUrl = $state('https://');
  let programLabel = $state('');
  let programTarget = $state('vscode://file/');
  let mediaNotice = $state('');

  let renderedHtml = $derived(markdownToHtml(value));

  const apiBase = resolveApiBaseUrl();

  function switchMode(nextMode: EditorMode) {
    if (mode === 'wysiwyg' && wysiwygEl) {
      onchange(htmlToMarkdown(wysiwygEl.innerHTML));
    }
    mode = nextMode;
  }

  function handleWysiwygBlur() {
    if (wysiwygEl) {
      const converted = htmlToMarkdown(wysiwygEl.innerHTML);
      if (converted !== value) {
        onchange(converted);
      }
    }
  }

  function insertAtCursor(snippet: string) {
    if (mode === 'wysiwyg' || !textareaEl) {
      const sep = value.endsWith('\n') || value === '' ? '' : '\n';
      onchange(`${value}${sep}${snippet}`);
      return;
    }

    const start = textareaEl.selectionStart;
    const end = textareaEl.selectionEnd;
    const next = `${value.slice(0, start)}${snippet}${value.slice(end)}`;
    onchange(next);

    requestAnimationFrame(() => {
      if (!textareaEl) return;
      textareaEl.focus();
      const pos = start + snippet.length;
      textareaEl.setSelectionRange(pos, pos);
    });
  }

  function insertMarkdownSnippet(prefix: string, suffix = '', placeholder = 'texte') {
    if (mode === 'wysiwyg' || !textareaEl) {
      insertAtCursor(`${prefix}${placeholder}${suffix}`);
      return;
    }

    const start = textareaEl.selectionStart;
    const end = textareaEl.selectionEnd;
    const selected = value.slice(start, end) || placeholder;
    const next = `${value.slice(0, start)}${prefix}${selected}${suffix}${value.slice(end)}`;
    onchange(next);

    requestAnimationFrame(() => {
      if (!textareaEl) return;
      textareaEl.focus();
      const cursor = start + prefix.length + selected.length + suffix.length;
      textareaEl.setSelectionRange(cursor, cursor);
    });
  }

  function handleInsertLink(e: SubmitEvent) {
    e.preventDefault();
    const url = linkUrl.trim();
    if (!url || !/^https?:\/\//i.test(url)) return;
    const label = linkLabel.trim() || url;
    insertAtCursor(`[${label}](${url})`);
    linkLabel = '';
    linkUrl = 'https://';
    showLinkBar = false;
  }

  function handleInsertProgram(e: SubmitEvent) {
    e.preventDefault();
    try {
      const md = buildProgramMarkdown(programLabel, programTarget);
      insertAtCursor(md);
      mediaNotice = `Lanceur « ${programLabel.trim() || programTarget.trim()} » inséré`;
      programLabel = '';
      showProgramBar = false;
    } catch (err) {
      mediaNotice = err instanceof Error ? err.message : 'URI programme invalide';
    }
  }

  function handlePreviewClick(e: MouseEvent) {
    const anchor = (e.target as HTMLElement | null)?.closest('a.rt-app-link') as HTMLAnchorElement | null;
    if (!anchor) return;
    const uri = anchor.dataset.programUri || anchor.getAttribute('href');
    if (!uri) return;
    if (isTauriEnvironment()) {
      e.preventDefault();
      void launchProgram(uri).catch((err) => {
        mediaNotice = err instanceof Error ? err.message : 'Échec ouverture programme';
      });
    }
  }

  async function processImageFile(file: File) {
    mediaNotice = `Traitement de ${file.name || 'image'}…`;

    // Si c'est un fichier SVG, on l'intègre directement comme bloc ```svg propre et éditable
    if (file.type === 'image/svg+xml' || file.name.toLowerCase().endsWith('.svg')) {
      const svgText = await file.text();
      insertAtCursor(`\n\`\`\`svg\n${svgText.trim()}\n\`\`\`\n`);
      mediaNotice = `SVG "${file.name}" intégré`;
      return;
    }

    // Lecture en DataURL base64
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result));
      reader.onerror = () => reject(new Error('Lecture image impossible'));
      reader.readAsDataURL(file);
    });

    const base64Part = dataUrl.split(',')[1] ?? '';
    const alt = file.name ? file.name.replace(/\.[^.]+$/, '') : 'Image collée';

    // Tentative d'upload vers le backend Rust (/api/v1/attachments) ; repli DataURL si hors-ligne
    try {
      const res = await fetch(`${apiBase}/attachments`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          filename: file.name || 'capture.png',
          mime_type: file.type || 'image/png',
          data_base64: base64Part
        })
      });
      if (res.ok) {
        const uploaded = (await res.json()) as { url: string };
        const origin = apiBase.replace(/\/api\/v1$/, '');
        insertAtCursor(`\n![${alt}](${origin}${uploaded.url})\n`);
        mediaNotice = `Image "${alt}" enregistrée sur le serveur`;
        return;
      }
    } catch {
      // Fallback DataURL en mode local
    }

    insertAtCursor(`\n![${alt}](${dataUrl})\n`);
    mediaNotice = `Image "${alt}" intégrée (mode local)`;
  }

  async function handleFileInput(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const files = input.files;
    if (!files || files.length === 0) return;
    for (const file of Array.from(files)) {
      await processImageFile(file);
    }
    input.value = '';
  }

  async function handlePaste(e: ClipboardEvent) {
    const items = e.clipboardData?.items;
    if (!items) return;

    for (const item of Array.from(items)) {
      if (item.type.startsWith('image/')) {
        e.preventDefault();
        const file = item.getAsFile();
        if (file) {
          await processImageFile(file);
        }
        return;
      }
    }
  }
</script>

<div class="rt-editor-wrapper">
  <div class="rt-editor-toolbar">
    <div style="display: flex; flex-wrap: wrap; gap: 0.3rem;">
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('# ', '', 'Titre')} title="Titre H1">H1</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('## ', '', 'Sous-titre')} title="Titre H2">H2</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('**', '**', 'gras')} title="Gras"><strong>G</strong></button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('*', '*', 'italique')} title="Italique"><em>I</em></button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('`', '`', 'code')} title="Code inline">&lt;/&gt;</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('\n```\n', '\n```\n', '// bloc de code')} title="Bloc de code">Bloc</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('- ', '', 'Élément')} title="Liste à puces">Liste</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('- [ ] ', '', 'Action à faire')} title="Checklist">☑ Tâche</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('> ', '', 'Note importante')} title="Citation">Citation</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => { showLinkBar = !showLinkBar; showPointerPicker = false; showProgramBar = false; }} title="Insérer une URL">🔗 URL</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => { showPointerPicker = !showPointerPicker; showLinkBar = false; showProgramBar = false; }} title="Pointer un fichier, doc, ticket ou projet">📌 Pointer</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => { showProgramBar = !showProgramBar; showLinkBar = false; showPointerPicker = false; }} title="Insérer un raccourci pour ouvrir un programme (VS Code, SSH, RDP, Slack, app locale…)">🚀 Programme</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => fileInputEl?.click()} title="Insérer une image ou un fichier SVG (vous pouvez aussi coller avec ⌘V / Ctrl+V)">🖼️ Image / SVG</button>
      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        onclick={() =>
          insertAtCursor(
            '\n```svg\n<svg viewBox="0 0 240 80" width="240" height="80" xmlns="http://www.w3.org/2000/svg">\n  <rect x="4" y="4" width="232" height="72" rx="8" fill="#1e87f0" fill-opacity="0.15" stroke="#1e87f0" stroke-width="2"/>\n  <text x="120" y="45" text-anchor="middle" fill="currentColor" font-size="14">Schéma SVG</text>\n</svg>\n```\n'
          )}
        title="Insérer un bloc SVG éditable"
      >
        SVG
      </button>
      <input
        bind:this={fileInputEl}
        type="file"
        accept="image/*,.svg"
        multiple
        style="display: none;"
        onchange={handleFileInput}
      />
    </div>

    <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.4rem; margin-left: auto;">
      {#if mediaNotice || statusText}
        <span style="font-size: 0.78rem; color: var(--rt-muted);">{mediaNotice || statusText}</span>
      {/if}

      <div role="group" aria-label="Exporter le document" style="display: flex; gap: 0.2rem;">
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => exportAsMarkdown(exportTitle, value)} title="Exporter en Markdown (.md)">MD</button>
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => exportAsHtml(exportTitle, value)} title="Exporter en page HTML autonome (.html)">HTML</button>
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => exportAsPdf(exportTitle, value)} title="Exporter / Imprimer en PDF">PDF</button>
      </div>

      {#if onSaveSnapshot}
        <button
          type="button"
          class="uk-button uk-button-default uk-button-small"
          onclick={onSaveSnapshot}
          title="Enregistrer un point de révision dans l'historique"
        >
          Révision
        </button>
      {/if}

      <div role="group" aria-label="Mode d'édition" style="display: flex; gap: 0.2rem;">
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-primary={mode === 'wysiwyg'}
          class:uk-button-default={mode !== 'wysiwyg'}
          onclick={() => switchMode('wysiwyg')}
        >
          WYSIWYG
        </button>
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-primary={mode === 'split'}
          class:uk-button-default={mode !== 'split'}
          onclick={() => switchMode('split')}
        >
          Split
        </button>
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-primary={mode === 'markdown'}
          class:uk-button-default={mode !== 'markdown'}
          onclick={() => switchMode('markdown')}
        >
          Markdown
        </button>
      </div>
    </div>
  </div>

  {#if showLinkBar}
    <form onsubmit={handleInsertLink} class="rt-link-bar">
      <input class="uk-input uk-form-small" type="text" placeholder="Texte du lien (optionnel)" bind:value={linkLabel} style="max-width: 220px;" />
      <input class="uk-input uk-form-small" type="url" required placeholder="https://exemple.com" bind:value={linkUrl} style="flex: 1;" />
      <button type="submit" class="uk-button uk-button-primary uk-button-small">Insérer</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (showLinkBar = false)}>Annuler</button>
    </form>
  {/if}

  {#if showProgramBar}
    <form onsubmit={handleInsertProgram} class="rt-link-bar">
      <select
        class="uk-select uk-form-small"
        style="max-width: 185px;"
        aria-label="Modèle de programme"
        onchange={(e) => {
          const id = (e.currentTarget as HTMLSelectElement).value;
          const preset = PROGRAM_PRESETS.find((p) => p.id === id);
          if (preset) {
            programTarget = preset.prefix;
            if (!programLabel) programLabel = `Ouvrir ${preset.label}`;
          }
        }}
      >
        <option value="">Modèle rapide…</option>
        {#each PROGRAM_PRESETS as preset (preset.id)}
          <option value={preset.id}>{preset.label}</option>
        {/each}
      </select>
      <input class="uk-input uk-form-small" type="text" placeholder="Libellé (ex: Ouvrir VS Code)" bind:value={programLabel} style="max-width: 210px;" />
      <input class="uk-input uk-form-small" type="text" required placeholder="vscode://file/..., ssh://..., rdp://..." bind:value={programTarget} style="flex: 1; min-width: 200px;" />
      <button type="submit" class="uk-button uk-button-primary uk-button-small">Insérer</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => (showProgramBar = false)}>Annuler</button>
    </form>
  {/if}

  {#if showPointerPicker}
    <PointerPicker
      onpick={(snippet, item) => {
        insertAtCursor(snippet);
        mediaNotice = `Pointeur « ${item.label} » inséré`;
        showPointerPicker = false;
      }}
      onclose={() => (showPointerPicker = false)}
    />
  {/if}

  <div class="rt-editor-body" class:rt-editor-split={mode === 'split'}>
    {#if mode === 'markdown' || mode === 'split'}
      <textarea
        bind:this={textareaEl}
        class="rt-markdown-input"
        value={value}
        oninput={(e) => onchange((e.currentTarget as HTMLTextAreaElement).value)}
        onpaste={handlePaste}
        placeholder="Rédigez en Markdown (# Titre, **gras**, URLs https://..., collez une image ⌘V / Ctrl+V ou utilisez 🖼️ Image / SVG)..."
        aria-label="Éditeur Markdown"
      ></textarea>
    {/if}

    {#if mode === 'wysiwyg'}
      <div
        bind:this={wysiwygEl}
        class="rt-wysiwyg-surface"
        contenteditable="true"
        role="textbox"
        aria-multiline="true"
        aria-label="Éditeur WYSIWYG"
        onblur={handleWysiwygBlur}
        onpaste={handlePaste}
      >
        {@html renderedHtml || '<p>Commencez à rédiger votre note ici…</p>'}
      </div>
    {:else if mode === 'split'}
      <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
      <div class="rt-wysiwyg-surface rt-preview-pane" aria-label="Aperçu WYSIWYG en direct" onclick={handlePreviewClick}>
        {@html renderedHtml || '<p style="color: var(--rt-muted);">L’aperçu enrichi s’affiche ici en temps réel…</p>'}
      </div>
    {/if}
  </div>
</div>

<style>
  .rt-editor-wrapper {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--rt-border);
    border-radius: 10px;
    background: var(--rt-surface);
    overflow: hidden;
    flex: 1;
    min-height: 460px;
  }

  .rt-editor-toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.45rem;
    padding: 0.65rem 0.85rem;
    border-bottom: 1px solid var(--rt-border);
    background: var(--rt-surface-alt);
  }

  .rt-link-bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.45rem;
    padding: 0.55rem 0.85rem;
    border-bottom: 1px solid var(--rt-border);
    background: var(--rt-bg);
  }

  .rt-editor-body {
    display: grid;
    grid-template-columns: 1fr;
    flex: 1;
    min-height: 400px;
  }

  .rt-editor-body.rt-editor-split {
    grid-template-columns: 1fr 1fr;
  }

  .rt-markdown-input {
    width: 100%;
    min-height: 400px;
    padding: 1rem;
    border: none;
    border-right: 1px solid var(--rt-border);
    background: var(--rt-bg);
    color: var(--rt-text);
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 0.92rem;
    line-height: 1.6;
    resize: none;
    outline: none;
  }

  .rt-wysiwyg-surface {
    padding: 1rem 1.25rem;
    background: var(--rt-surface);
    color: var(--rt-text);
    line-height: 1.65;
    overflow-y: auto;
    outline: none;
  }

  .rt-wysiwyg-surface :global(pre) {
    background: var(--rt-bg);
    border: 1px solid var(--rt-border);
    border-radius: 6px;
    padding: 0.75rem 1rem;
    overflow-x: auto;
  }

  .rt-wysiwyg-surface :global(blockquote) {
    border-left: 3px solid var(--rt-accent);
    margin: 0.75rem 0;
    padding: 0.25rem 0.9rem;
    color: var(--rt-muted);
    background: var(--rt-surface-alt);
    border-radius: 0 6px 6px 0;
  }

  .rt-wysiwyg-surface :global(.rt-checklist) {
    list-style: none;
    padding-left: 0.25rem;
  }

  .rt-wysiwyg-surface :global(.rt-image-figure) {
    margin: 0.85rem 0;
    text-align: center;
  }

  .rt-wysiwyg-surface :global(.rt-image-figure img) {
    max-width: 100%;
    height: auto;
    border-radius: 8px;
    border: 1px solid var(--rt-border);
  }

  .rt-wysiwyg-surface :global(.rt-image-figure figcaption) {
    font-size: 0.8rem;
    color: var(--rt-muted);
    margin-top: 0.25rem;
  }

  .rt-wysiwyg-surface :global(.rt-svg-embed) {
    margin: 0.85rem 0;
    text-align: center;
  }

  .rt-wysiwyg-surface :global(.rt-svg-embed svg) {
    max-width: 100%;
    height: auto;
  }
</style>
