/**
 * Convertisseur léger et sûr Markdown <-> HTML pour l'éditeur hybride Assistant R.T.
 * Protège contre l'injection HTML (échappement strict avant transformation Markdown).
 */

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function renderInline(line: string): string {
  let out = escapeHtml(line);
  // Code inline
  out = out.replace(/`([^`]+)`/g, '<code>$1</code>');
  // Gras
  out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  // Italique
  out = out.replace(/\*([^*]+)\*/g, '<em>$1</em>');
  // Liens http/https uniquement
  out = out.replace(
    /\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)/g,
    '<a href="$2" target="_blank" rel="noopener noreferrer">$1</a>'
  );
  return out;
}

/**
 * Convertit du Markdown canonique en HTML sûr pour le rendu / mode WYSIWYG.
 */
export function markdownToHtml(md: string): string {
  const lines = md.replace(/\r\n/g, '\n').split('\n');
  const html: string[] = [];
  let inCodeBlock = false;
  let codeBuffer: string[] = [];
  let inList = false;

  const closeList = () => {
    if (inList) {
      html.push('</ul>');
      inList = false;
    }
  };

  for (const rawLine of lines) {
    const line = rawLine;

    if (line.trim().startsWith('```')) {
      closeList();
      if (!inCodeBlock) {
        inCodeBlock = true;
        codeBuffer = [];
      } else {
        html.push(`<pre><code>${escapeHtml(codeBuffer.join('\n'))}</code></pre>`);
        inCodeBlock = false;
      }
      continue;
    }

    if (inCodeBlock) {
      codeBuffer.push(line);
      continue;
    }

    if (line.trim() === '') {
      closeList();
      continue;
    }

    if (/^---+$/.test(line.trim())) {
      closeList();
      html.push('<hr />');
      continue;
    }

    const h3 = line.match(/^###\s+(.+)/);
    if (h3) {
      closeList();
      html.push(`<h3>${renderInline(h3[1])}</h3>`);
      continue;
    }

    const h2 = line.match(/^##\s+(.+)/);
    if (h2) {
      closeList();
      html.push(`<h2>${renderInline(h2[1])}</h2>`);
      continue;
    }

    const h1 = line.match(/^#\s+(.+)/);
    if (h1) {
      closeList();
      html.push(`<h1>${renderInline(h1[1])}</h1>`);
      continue;
    }

    const quote = line.match(/^>\s?(.*)/);
    if (quote) {
      closeList();
      html.push(`<blockquote>${renderInline(quote[1])}</blockquote>`);
      continue;
    }

    const task = line.match(/^-\s+\[([ xX])\]\s+(.+)/);
    if (task) {
      if (!inList) {
        html.push('<ul class="rt-checklist">');
        inList = true;
      }
      const checked = task[1].toLowerCase() === 'x' ? ' checked' : '';
      html.push(
        `<li data-task="${checked ? 'done' : 'todo'}"><input type="checkbox"${checked} disabled /> ${renderInline(task[2])}</li>`
      );
      continue;
    }

    const bullet = line.match(/^[-*]\s+(.+)/);
    if (bullet) {
      if (!inList) {
        html.push('<ul>');
        inList = true;
      }
      html.push(`<li>${renderInline(bullet[1])}</li>`);
      continue;
    }

    closeList();
    html.push(`<p>${renderInline(line)}</p>`);
  }

  closeList();
  if (inCodeBlock) {
    html.push(`<pre><code>${escapeHtml(codeBuffer.join('\n'))}</code></pre>`);
  }

  return html.join('\n');
}

/**
 * Convertit le HTML édité dans une zone WYSIWYG (contenteditable) vers du Markdown canonique.
 */
export function htmlToMarkdown(html: string): string {
  let md = html
    .replace(/\r\n/g, '\n')
    .replace(/<pre><code>([\s\S]*?)<\/code><\/pre>/gi, '\n```\n$1\n```\n')
    .replace(/<h1[^>]*>([\s\S]*?)<\/h1>/gi, '\n# $1\n')
    .replace(/<h2[^>]*>([\s\S]*?)<\/h2>/gi, '\n## $1\n')
    .replace(/<h3[^>]*>([\s\S]*?)<\/h3>/gi, '\n### $1\n')
    .replace(/<blockquote[^>]*>([\s\S]*?)<\/blockquote>/gi, '\n> $1\n')
    .replace(/<hr\s*\/?>/gi, '\n---\n')
    .replace(/<li[^>]*data-task="done"[^>]*>[\s\S]*?<\/input>\s*([\s\S]*?)<\/li>/gi, '- [x] $1\n')
    .replace(/<li[^>]*data-task="todo"[^>]*>[\s\S]*?<\/input>\s*([\s\S]*?)<\/li>/gi, '- [ ] $1\n')
    .replace(/<li[^>]*>([\s\S]*?)<\/li>/gi, '- $1\n')
    .replace(/<\/?(ul|ol)[^>]*>/gi, '\n')
    .replace(/<strong[^>]*>([\s\S]*?)<\/strong>/gi, '**$1**')
    .replace(/<b[^>]*>([\s\S]*?)<\/b>/gi, '**$1**')
    .replace(/<em[^>]*>([\s\S]*?)<\/em>/gi, '*$1*')
    .replace(/<i[^>]*>([\s\S]*?)<\/i>/gi, '*$1*')
    .replace(/<code[^>]*>([\s\S]*?)<\/code>/gi, '`$1`')
    .replace(/<a[^>]*href="([^"]+)"[^>]*>([\s\S]*?)<\/a>/gi, '[$2]($1)')
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<\/(p|div)>/gi, '\n\n')
    .replace(/<[^>]+>/g, '');

  md = md
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&nbsp;/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/\n{3,}/g, '\n\n')
    .trim();

  return md;
}
