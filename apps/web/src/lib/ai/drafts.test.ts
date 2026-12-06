import { describe, expect, it } from 'vitest';
import { buildFallbackDraft } from './drafts';

describe('Générateur IA local de repli (Tickets & Documentation)', () => {
  it('structure une note brute en Ticket avec critères d’acceptation', () => {
    const draft = buildFallbackDraft('ticket', 'Corriger la fuite mémoire sur le worker\nVérifier les métriques Podman');
    expect(draft.mode).toBe('ticket');
    expect(draft.suggested_title).toContain('Corriger la fuite mémoire');
    expect(draft.content_md).toContain('## Critères d’acceptation');
    expect(draft.content_md).toContain('- [ ]');
  });

  it('structure une dictée en Documentation / Procédure', () => {
    const draft = buildFallbackDraft('doc', 'Sauvegarde PostgreSQL quotidienne\nExécuter pg_dump vers RustFS');
    expect(draft.mode).toBe('doc');
    expect(draft.content_md).toContain('## 3. Procédure pas à pas');
    expect(draft.content_md).toContain('1. Sauvegarde PostgreSQL quotidienne');
  });
});
