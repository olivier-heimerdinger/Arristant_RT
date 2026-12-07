import { describe, expect, it } from 'vitest';
import { buildProjectReportMarkdown, buildTicketReportMarkdown } from '$lib/editor/export';
import { structurePdfTextToMarkdown } from './importer';

describe('PDF import & export workflows', () => {
  it('structure le texte extrait d’un PDF en Markdown avec titre et clé projet suggérée', () => {
    const res = structurePdfTextToMarkdown('audit_securite_2026.pdf', [
      'Audit Sécurité Infrastructure\nPoints critiques identifiés sur le pare-feu.',
      'Plan de remédiation en 3 étapes.'
    ]);

    expect(res.title).toBe('Audit Sécurité Infrastructure');
    expect(res.suggestedKey).toBe('AUDITS');
    expect(res.pageCount).toBe(2);
    expect(res.markdown).toContain('## Page 1');
    expect(res.markdown).toContain('## Page 2');
    expect(res.markdown).toContain('Plan de remédiation');
  });

  it('génère les rapports Markdown pour export PDF de Ticket et de Projet', () => {
    const ticketMd = buildTicketReportMarkdown(
      {
        id: 't1',
        project_id: 'p1',
        folder_id: null,
        code: 'INFRA-7',
        title: 'Mettre à jour PostgreSQL',
        description_md: 'Upgrade 16 → 17',
        ticket_type: 'task',
        priority: 'high',
        column_id: 'c1',
        kanban_position: 0,
        source_page_id: null,
        start_date: '2026-12-07T00:00:00Z',
        due_date: '2026-12-10T00:00:00Z',
        estimated_minutes: 90,
        remaining_minutes: null,
        progress_percent: 40,
        is_milestone: false,
        created_at: '2026-12-07T00:00:00Z',
        updated_at: '2026-12-07T00:00:00Z',
        deleted_at: null
      },
      [{ id: 'te1', ticket_id: 't1', category: 'dev', duration_minutes: 45, note: 'Tests', logged_at: '2026-12-07T00:00:00Z' }]
    );
    expect(ticketMd).toContain('# INFRA-7 — Mettre à jour PostgreSQL');
    expect(ticketMd).toContain('45 min au total');

    const projMd = buildProjectReportMarkdown(
      {
        id: 'p1',
        folder_id: null,
        key: 'INFRA',
        name: 'Infrastructure Core',
        description: 'Socle serveurs',
        color: '#1e87f0',
        created_at: '2026-12-07T00:00:00Z',
        updated_at: '2026-12-07T00:00:00Z',
        deleted_at: null
      },
      []
    );
    expect(projMd).toContain('# Projet INFRA — Infrastructure Core');
    expect(projMd).toContain('Socle serveurs');
  });
});
