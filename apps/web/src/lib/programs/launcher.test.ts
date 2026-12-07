import { describe, expect, it } from 'vitest';
import { markdownToHtml } from '$lib/editor/markdown';
import { buildProgramMarkdown, isAllowedProgramTarget } from './launcher';

describe('program launcher', () => {
  it('autorise les schémas applicatifs sûrs et rejette javascript:/data:', () => {
    expect(isAllowedProgramTarget('vscode://file/Users/olhei/Dev/NoteRust')).toBe(true);
    expect(isAllowedProgramTarget('ssh://admin@10.0.0.5')).toBe(true);
    expect(isAllowedProgramTarget('rdp://full%20address=s:srv')).toBe(true);
    expect(isAllowedProgramTarget('javascript:alert(1)')).toBe(false);
    expect(isAllowedProgramTarget('data:text/html,<script>1</script>')).toBe(false);
  });

  it('génère et rend un lien programme cliquable en HTML sûr', () => {
    const md = buildProgramMarkdown('Ouvrir dans VS Code', 'vscode://file/Users/olhei/Dev/NoteRust');
    expect(md).toBe('[🚀 Ouvrir dans VS Code](vscode://file/Users/olhei/Dev/NoteRust)');

    const html = markdownToHtml(`Action : ${md}`);
    expect(html).toContain('class="rt-app-link"');
    expect(html).toContain('href="vscode://file/Users/olhei/Dev/NoteRust"');
  });
});
