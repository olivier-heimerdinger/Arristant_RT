import { describe, expect, it } from 'vitest';
import { htmlToMarkdown, markdownToHtml } from './markdown';

describe('Convertisseur Markdown <-> HTML (Éditeur Hybride)', () => {
  it('convertit titres, listes, checklists, code et formatage inline', () => {
    const md = [
      '# Architecture Rust',
      '',
      'Un texte en **gras**, en *italique* et `cargo test`.',
      '',
      '- [x] Migrations SQLite',
      '- [ ] Index Tantivy',
      '',
      '> Décision validée ADR-0001'
    ].join('\n');

    const html = markdownToHtml(md);

    expect(html).toContain('<h1>Architecture Rust</h1>');
    expect(html).toContain('<strong>gras</strong>');
    expect(html).toContain('<em>italique</em>');
    expect(html).toContain('<code>cargo test</code>');
    expect(html).toContain('data-task="done"');
    expect(html).toContain('data-task="todo"');
    expect(html).toContain('<blockquote>Décision validée ADR-0001</blockquote>');
  });

  it('échappe les balises HTML dangereuses (protection XSS)', () => {
    const html = markdownToHtml('<script>alert("xss")</script>');
    expect(html).not.toContain('<script>');
    expect(html).toContain('&lt;script&gt;');
  });

  it('reconvertit le HTML WYSIWYG vers du Markdown propre', () => {
    const html = '<h2>Sprint 2</h2><p>Texte <strong>important</strong> et <code>cmd</code></p><ul><li>Point A</li></ul>';
    const md = htmlToMarkdown(html);

    expect(md).toContain('## Sprint 2');
    expect(md).toContain('Texte **important** et `cmd`');
    expect(md).toContain('- Point A');
  });
});
