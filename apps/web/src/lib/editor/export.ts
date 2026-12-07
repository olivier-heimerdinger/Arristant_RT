import { markdownToHtml } from '$lib/editor/markdown';
import type { Project, Ticket, TimeEntry } from '$lib/transport/client';

function safeSlug(title: string): string {
  return (
    title
      .trim()
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-|-$/g, '') || 'document'
  );
}

function escapeTitle(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

/**
 * Génère un document HTML5 autonome, stylisé et prêt pour archivage ou impression PDF.
 */
export function buildStandaloneHtml(title: string, markdown: string): string {
  const bodyHtml = markdownToHtml(markdown);
  const safeTitle = escapeTitle(title || 'Document Assistant R.T.');

  return `<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>${safeTitle}</title>
  <style>
    @page { margin: 18mm; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      color: #1a202c;
      background: #ffffff;
      max-width: 860px;
      margin: 2rem auto;
      padding: 0 1.25rem;
      line-height: 1.65;
    }
    h1, h2, h3 { color: #0f172a; margin-top: 1.5rem; }
    a { color: #1e87f0; }
    code {
      background: #f1f5f9;
      color: #b91c1c;
      padding: 0.1rem 0.35rem;
      border-radius: 4px;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 0.9em;
    }
    pre {
      background: #0f172a;
      color: #e2e8f0;
      padding: 0.9rem 1rem;
      border-radius: 8px;
      overflow-x: auto;
    }
    pre code { background: transparent; color: inherit; padding: 0; }
    blockquote {
      border-left: 4px solid #1e87f0;
      margin: 1rem 0;
      padding: 0.35rem 1rem;
      background: #f8fafc;
      color: #475569;
    }
    .rt-checklist { list-style: none; padding-left: 0.25rem; }
    .rt-image-figure { margin: 1rem 0; text-align: center; }
    .rt-image-figure img { max-width: 100%; height: auto; border-radius: 6px; border: 1px solid #e2e8f0; }
    .rt-image-figure figcaption { font-size: 0.85rem; color: #64748b; margin-top: 0.35rem; }
    .rt-svg-embed { margin: 1rem 0; text-align: center; }
    .rt-svg-embed svg { max-width: 100%; height: auto; }
    .rt-export-footer {
      margin-top: 3rem;
      padding-top: 0.75rem;
      border-top: 1px solid #e2e8f0;
      font-size: 0.78rem;
      color: #64748b;
    }
  </style>
</head>
<body>
  ${bodyHtml}
  <footer class="rt-export-footer">
    Exporté depuis Assistant R.T. le ${new Date().toLocaleDateString('fr-FR')}
  </footer>
</body>
</html>`;
}

function downloadBlob(filename: string, content: string, mime: string): void {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

export function exportAsMarkdown(title: string, markdown: string): void {
  downloadBlob(`${safeSlug(title)}.md`, markdown, 'text/markdown;charset=utf-8');
}

export function exportAsHtml(title: string, markdown: string): void {
  const html = buildStandaloneHtml(title, markdown);
  downloadBlob(`${safeSlug(title)}.html`, html, 'text/html;charset=utf-8');
}

/**
 * Ouvre le document mis en page dans une vue d'impression dédiée permettant l'enregistrement en PDF.
 */
export function exportAsPdf(title: string, markdown: string): void {
  const html = buildStandaloneHtml(title, markdown);
  const win = window.open('', '_blank', 'width=960,height=760');
  if (!win) {
    // Repli si le bloqueur de popups empêche l'ouverture
    exportAsHtml(title, markdown);
    return;
  }
  win.document.open();
  win.document.write(html);
  win.document.close();
  win.focus();
  setTimeout(() => {
    win.print();
  }, 250);
}

/**
 * Construit le Markdown structuré d'une fiche Ticket pour export PDF.
 */
export function buildTicketReportMarkdown(ticket: Ticket, timeEntries: TimeEntry[] = []): string {
  const lines: string[] = [
    `# ${ticket.code} — ${ticket.title}`,
    '',
    `- **Type** : \`${ticket.ticket_type}\``,
    `- **Priorité** : \`${ticket.priority}\``,
    `- **Avancement** : ${ticket.progress_percent}%`
  ];
  if (ticket.start_date) lines.push(`- **Début** : ${ticket.start_date.slice(0, 10)}`);
  if (ticket.due_date) lines.push(`- **Échéance** : ${ticket.due_date.slice(0, 10)}`);
  if (ticket.estimated_minutes) lines.push(`- **Estimation** : ${ticket.estimated_minutes} min`);

  lines.push('', '## Description', '', ticket.description_md || '_Aucune description._');

  if (timeEntries.length > 0) {
    const total = timeEntries.reduce((acc, e) => acc + e.duration_minutes, 0);
    lines.push('', `## Temps passés (${total} min au total)`, '');
    for (const entry of timeEntries) {
      lines.push(
        `- **${entry.category}** : ${entry.duration_minutes} min${entry.note ? ` — ${entry.note}` : ''}`
      );
    }
  }
  return lines.join('\n');
}

export function exportTicketAsPdf(ticket: Ticket, timeEntries: TimeEntry[] = []): void {
  exportAsPdf(`${ticket.code} — ${ticket.title}`, buildTicketReportMarkdown(ticket, timeEntries));
}

/**
 * Construit le Markdown structuré d'une synthèse Projet (+ ses tickets) pour export PDF.
 */
export function buildProjectReportMarkdown(project: Project, tickets: Ticket[] = []): string {
  const total = tickets.length;
  const done = tickets.filter((t) => t.progress_percent >= 100).length;
  const avg =
    total > 0 ? Math.round(tickets.reduce((acc, t) => acc + t.progress_percent, 0) / total) : 0;

  const lines: string[] = [
    `# Projet ${project.key} — ${project.name}`,
    '',
    `- **Clé** : \`${project.key}\``,
    `- **Tickets actifs** : ${total} (dont ${done} terminés — avancement moyen ${avg}%)`,
    '',
    '## Description & Pointeurs',
    '',
    project.description || '_Aucune description renseignée._',
    '',
    '## Liste des Tickets',
    ''
  ];

  if (tickets.length === 0) {
    lines.push('_Aucun ticket associé à ce projet._');
  } else {
    for (const t of tickets) {
      lines.push(
        `- **${t.code}** — ${t.title} _(${t.ticket_type}, priorité ${t.priority}, ${t.progress_percent}%)_`
      );
    }
  }
  return lines.join('\n');
}

export function exportProjectAsPdf(project: Project, tickets: Ticket[] = []): void {
  exportAsPdf(`Projet ${project.key} — ${project.name}`, buildProjectReportMarkdown(project, tickets));
}
