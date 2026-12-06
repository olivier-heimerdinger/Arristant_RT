<script lang="ts">
  import { htmlToMarkdown, markdownToHtml } from '$lib/editor/markdown';

  export type EditorMode = 'wysiwyg' | 'markdown' | 'split';

  interface Props {
    value: string;
    onchange: (nextMarkdown: string) => void;
    onSaveSnapshot?: () => void;
    statusText?: string;
  }

  let { value, onchange, onSaveSnapshot, statusText = '' }: Props = $props();

  let mode = $state<EditorMode>('split');
  let wysiwygEl = $state<HTMLDivElement | null>(null);
  let textareaEl = $state<HTMLTextAreaElement | null>(null);

  let renderedHtml = $derived(markdownToHtml(value));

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

  function insertMarkdownSnippet(prefix: string, suffix = '', placeholder = 'texte') {
    if (mode === 'wysiwyg') {
      // Pour les actions structurantes en mode WYSIWYG, on applique sur le Markdown source
      const next = value.endsWith('\n') || value === '' ? `${value}${prefix}${placeholder}${suffix}` : `${value}\n${prefix}${placeholder}${suffix}`;
      onchange(next);
      return;
    }

    if (!textareaEl) {
      onchange(`${value}\n${prefix}${placeholder}${suffix}`);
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
</script>

<div class="rt-editor-wrapper">
  <div class="rt-editor-toolbar">
    <div style="display: flex; flex-wrap: wrap; gap: 0.35rem;">
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('# ', '', 'Titre')} title="Titre H1">H1</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('## ', '', 'Sous-titre')} title="Titre H2">H2</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('**', '**', 'gras')} title="Gras"><strong>G</strong></button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('*', '*', 'italique')} title="Italique"><em>I</em></button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('`', '`', 'code')} title="Code inline">&lt;/&gt;</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('\n```\n', '\n```\n', '// bloc de code')} title="Bloc de code">Bloc</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('- ', '', 'Élément')} title="Liste à puces">Liste</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('- [ ] ', '', 'Action à faire')} title="Checklist">☑ Tâche</button>
      <button type="button" class="uk-button uk-button-default uk-button-small" onclick={() => insertMarkdownSnippet('> ', '', 'Note importante')} title="Citation">Citation</button>
    </div>

    <div style="display: flex; align-items: center; gap: 0.5rem; margin-left: auto;">
      {#if statusText}
        <span style="font-size: 0.8rem; color: var(--rt-muted);">{statusText}</span>
      {/if}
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
      <div role="group" aria-label="Mode d'édition" style="display: flex; gap: 0.25rem;">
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

  <div class="rt-editor-body" class:rt-editor-split={mode === 'split'}>
    {#if mode === 'markdown' || mode === 'split'}
      <textarea
        bind:this={textareaEl}
        class="rt-markdown-input"
        value={value}
        oninput={(e) => onchange((e.currentTarget as HTMLTextAreaElement).value)}
        placeholder="Rédigez en Markdown (# Titre, **gras**, - [ ] tâche, ```code```)..."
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
      >
        {@html renderedHtml || '<p>Commencez à rédiger votre note ici…</p>'}
      </div>
    {:else if mode === 'split'}
      <div class="rt-wysiwyg-surface rt-preview-pane" aria-label="Aperçu WYSIWYG en direct">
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
    gap: 0.5rem;
    padding: 0.65rem 0.85rem;
    border-bottom: 1px solid var(--rt-border);
    background: var(--rt-surface-alt);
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
</style>
