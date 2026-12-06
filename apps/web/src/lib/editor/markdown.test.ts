import { describe, expect, it } from 'vitest';
import { buildStandaloneHtml } from './export';
import { htmlToMarkdown, markdownToHtml, sanitizeSvg } from './markdown';

describe('Convertisseur Markdown <-> HTML (Éditeur Hybride + Médias & SVG)', () => {
  it('convertit titres, listes, checklists, code, liens et URLs brutes', () => {
    const md = [
      '# Architecture Rust',
      '',
      'Un texte en **gras**, en *italique* et `cargo test`.',
      'Lien explicite : [Podman](https://podman.io) et URL directe : https://svelte.dev.',
      '',
      '- [x] Migrations SQLite',
      '- [ ] Index Tantivy',
      '',
      '> Décision validée ADR-0001'
    ].join('\n');

    const html = markdownToHtml(md);

    expect(html).toContain('<h1>Architecture Rust</h1>');
    expect(html).toContain('<strong>gras</strong>');
    expect(html).toContain('href="https://podman.io"');
    expect(html).toContain('href="https://svelte.dev"');
    expect(html).toContain('data-task="done"');
    expect(html).toContain('<blockquote>Décision validée ADR-0001</blockquote>');
  });

  it('rend les images Markdown sûres et les blocs SVG sanitisés', () => {
    const md = [
      '![Schéma réseau](data:image/png;base64,iVBORw0KGgo=)',
      '',
      '```svg',
      '<svg viewBox="0 0 100 40" onclick="alert(1)"><script>evil()</script><rect width="100" height="40" /></svg>',
      '```'
    ].join('\n');

    const html = markdownToHtml(md);
    expect(html).toContain('<img src="data:image/png;base64,iVBORw0KGgo=" alt="Schéma réseau"');
    expect(html).toContain('<div class="rt-svg-embed">');
    expect(html).toContain('<rect width="100" height="40" />');
    expect(html).not.toContain('<script>');
    expect(html).not.toContain('onclick');
  });

  it('échappe les balises HTML dangereuses (protection XSS)', () => {
    const html = markdownToHtml('<script>alert("xss")</script>');
    expect(html).not.toContain('<script>');
    expect(html).toContain('&lt;script&gt;');
  });

  it('sanitizeSvg nettoie les événements et scripts', () => {
    const clean = sanitizeSvg('<svg onload="x()"><script>bad()</script><circle r="5"/></svg>');
    expect(clean).not.toContain('onload');
    expect(clean).not.toContain('<script>');
    expect(clean).toContain('<circle r="5"/>');
  });

  it('reconvertit le HTML WYSIWYG (y compris images) vers du Markdown propre', () => {
    const html =
      '<h2>Sprint 7</h2><p>Texte <strong>important</strong></p><img src="https://example.com/a.png" alt="Logo" />';
    const md = htmlToMarkdown(html);

    expect(md).toContain('## Sprint 7');
    expect(md).toContain('Texte **important**');
    expect(md).toContain('![Logo](https://example.com/a.png)');
  });

  it('génère un document HTML autonome complet pour export HTML / PDF', () => {
    const doc = buildStandaloneHtml('Procédure Podman', '# Procédure\n\nVoir https://podman.io');
    expect(doc).toContain('<!doctype html>');
    expect(doc).toContain('<title>Procédure Podman</title>');
    expect(doc).toContain('<h1>Procédure</h1>');
    expect(doc).toContain('href="https://podman.io"');
  });
});
