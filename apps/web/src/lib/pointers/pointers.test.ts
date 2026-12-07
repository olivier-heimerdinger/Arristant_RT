import { describe, expect, it } from 'vitest';
import { markdownToHtml } from '$lib/editor/markdown';
import {
  buildPointerMarkdown,
  docToPointer,
  fileToPointer,
  projectToPointer,
  ticketToPointer
} from './pointers';

describe('cross-linking pointers', () => {
  it('génère des pointeurs Markdown cliquables pour fichiers, docs, tickets et projets', () => {
    const fileMd = buildPointerMarkdown(
      fileToPointer({
        id: 'f1',
        workspace_id: 'w1',
        folder_id: null,
        filename: 'specs-infra.pdf',
        mime_type: 'application/pdf',
        size_bytes: 12000,
        storage_key: '123_specs-infra.pdf',
        created_at: '2026-12-07T10:00:00Z'
      })
    );
    expect(fileMd).toBe('[📎 specs-infra.pdf](/api/v1/attachments/123_specs-infra.pdf)');

    const docMd = buildPointerMarkdown(
      docToPointer({
        id: 'p1',
        section_id: 's1',
        parent_page_id: null,
        folder_id: null,
        title: 'Architecture Podman',
        slug: 'architecture-podman',
        content_md: '',
        kind: 'doc',
        position: 0,
        is_pinned: false,
        created_at: '2026-12-07T10:00:00Z',
        updated_at: '2026-12-07T10:00:00Z',
        deleted_at: null
      })
    );
    expect(docMd).toBe('[📄 Architecture Podman](/docs?doc=p1)');

    const ticketMd = buildPointerMarkdown(
      ticketToPointer({
        id: 't1',
        project_id: 'pr1',
        folder_id: null,
        code: 'INFRA-1',
        title: 'Configurer Traefik',
        description_md: '',
        ticket_type: 'task',
        priority: 'high',
        column_id: 'c1',
        kanban_position: 0,
        source_page_id: null,
        start_date: null,
        due_date: null,
        estimated_minutes: null,
        remaining_minutes: null,
        progress_percent: 0,
        is_milestone: false,
        created_at: '2026-12-07T10:00:00Z',
        updated_at: '2026-12-07T10:00:00Z',
        deleted_at: null
      })
    );
    expect(ticketMd).toBe('[🎫 INFRA-1 — Configurer Traefik](/kanban?project=pr1&ticket=t1)');

    const projectMd = buildPointerMarkdown(
      projectToPointer({
        id: 'pr1',
        folder_id: null,
        key: 'INFRA',
        name: 'Infrastructure Core',
        description: null,
        color: '#1e87f0',
        created_at: '2026-12-07T10:00:00Z',
        updated_at: '2026-12-07T10:00:00Z',
        deleted_at: null
      })
    );
    expect(projectMd).toBe('[📦 INFRA — Infrastructure Core](/kanban?project=pr1)');
  });

  it('rend les pointeurs internes en balises <a> sûres dans markdownToHtml', () => {
    const html = markdownToHtml(
      'Voir [📄 Architecture](/docs?doc=p1) et [📎 specs.pdf](/api/v1/attachments/123_specs.pdf)'
    );
    expect(html).toContain('<a href="/docs?doc=p1">📄 Architecture</a>');
    expect(html).toContain(
      '<a href="/api/v1/attachments/123_specs.pdf" target="_blank" rel="noopener noreferrer">📎 specs.pdf</a>'
    );
  });
});
