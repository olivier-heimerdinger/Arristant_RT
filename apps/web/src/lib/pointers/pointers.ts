import type { Page, Project, StoredFile, Ticket } from '$lib/transport/client';

export type PointerKind = 'file' | 'doc' | 'ticket' | 'project';

export interface PointerItem {
  kind: PointerKind;
  id: string;
  label: string;
  subtitle?: string;
  url: string;
}

export function fileToPointer(file: StoredFile): PointerItem {
  return {
    kind: 'file',
    id: file.id,
    label: file.filename,
    subtitle: file.mime_type,
    url: `/api/v1/attachments/${encodeURIComponent(file.storage_key)}`
  };
}

export function docToPointer(page: Page): PointerItem {
  return {
    kind: 'doc',
    id: page.id,
    label: page.title,
    url: `/docs?doc=${encodeURIComponent(page.id)}`
  };
}

export function ticketToPointer(ticket: Ticket): PointerItem {
  return {
    kind: 'ticket',
    id: ticket.id,
    label: `${ticket.code} — ${ticket.title}`,
    url: `/kanban?project=${encodeURIComponent(ticket.project_id)}&ticket=${encodeURIComponent(ticket.id)}`
  };
}

export function projectToPointer(project: Project): PointerItem {
  return {
    kind: 'project',
    id: project.id,
    label: `${project.key} — ${project.name}`,
    url: `/kanban?project=${encodeURIComponent(project.id)}`
  };
}

/**
 * Formate un pointeur cliquable en Markdown standard (rendu en lien sûr dans HybridEditor).
 */
export function buildPointerMarkdown(item: PointerItem): string {
  const icon: Record<PointerKind, string> = {
    file: '📎',
    doc: '📄',
    ticket: '🎫',
    project: '📦'
  };
  const safeLabel = item.label.replace(/[\[\]]/g, '');
  return `[${icon[item.kind]} ${safeLabel}](${item.url})`;
}
