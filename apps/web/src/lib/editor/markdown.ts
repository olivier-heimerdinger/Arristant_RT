/**
 * Convertisseur sûr Markdown <-> HTML pour l'éditeur hybride Assistant R.T.
 * Supporte : titres, listes, checklists, code, citations, URLs (Markdown + auto-link),
 * images (http/https, /api/v1/attachments, data:image/*) et blocs SVG sanitisés.
 */

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export function isSafeImageSrc(src: string): boolean {
  const s = src.trim();
  return (
    /^https?:\/\/[^\s"'<>]+$/i.test(s) ||
    /^\/api\/v1\/attachments\/[a-zA-Z0-9._-]+$/.test(s) ||
    /^data:image\/(png|jpeg|jpg|webp|gif|svg\+xml);base64,[A-Za-z0-9+/=]+$/i.test(s)
  );
}

/**
 * Sanitise un bloc SVG avant rendu inline (retire scripts, handlers on*, foreignObject, javascript:).
 */
export function sanitizeSvg(rawSvg: string): string {
  return rawSvg
    .replace(/<script[\s\S]*?<\/script>/gi, '')
    .replace(/<foreignObject[\s\S]*?<\/foreignObject>/gi, '')
    .replace(/\son[a-z]+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/gi, '')
    .replace(/javascript:/gi, '')
    .trim();
}

function renderInline(line: string): string {
  // Protéger les images Markdown ![alt](src) avant l'échappement
  const placeholders: string[] = [];
  let working = line.replace(/!\[([^\]]*)\]\(([^)\s]+)\)/g, (_m, alt: string, src: string) => {
    if (!isSafeImageSrc(src)) return escapeHtml(_m);
    const idx = placeholders.length;
    placeholders.push(
      `<figure class="rt-image-figure"><img src="${escapeHtml(src)}" alt="${escapeHtml(alt)}" loading="lazy" />${alt ? `<figcaption>${escapeHtml(alt)}</figcaption>` : ''}</figure>`
    );
    return `%%RT_PH_${idx}%%`;
  });

  // Protéger les liens Markdown externes, internes et URI de programmes (vscode://, ssh://, rdp://, etc.)
  working = working.replace(
    /\[([^\]]+)\]\(((?:https?:\/\/|\/(?:docs|kanban|notes|gantt|api\/v1\/attachments)|(?:vscode|cursor|zed|jetbrains|obsidian|ssh|rdp|vnc|slack|msteams|figma|iterm2|terminal|mailto|tel|file):)[^\s)]+)\)/gi,
    (_m, label: string, url: string) => {
      const idx = placeholders.length;
      const isWebExternal = /^https?:\/\//i.test(url) || url.startsWith('/api/v1/attachments/');
      const isInternal = url.startsWith('/');
      const isProgram = !isWebExternal && !isInternal;
      if (isProgram) {
        placeholders.push(
          `<a class="rt-app-link" href="${escapeHtml(url)}" data-program-uri="${escapeHtml(url)}">${escapeHtml(label)}</a>`
        );
      } else {
        const attrs = isWebExternal ? ' target="_blank" rel="noopener noreferrer"' : '';
        placeholders.push(`<a href="${escapeHtml(url)}"${attrs}>${escapeHtml(label)}</a>`);
      }
      return `%%RT_PH_${idx}%%`;
    }
  );

  // Échapper le reste
  let out = escapeHtml(working);

  // Code inline
  out = out.replace(/`([^`]+)`/g, '<code>$1</code>');
  // Gras
  out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  // Italique
  out = out.replace(/\*([^*]+)\*/g, '<em>$1</em>');

  // Auto-link des URLs brutes (http:// ou https://)
  out = out.replace(/(https?:\/\/[^\s<]+)/g, (url) => {
    const clean = url.replace(/[.,;:!?)]+$/, '');
    const trailing = url.slice(clean.length);
    return `<a href="${clean}" target="_blank" rel="noopener noreferrer">${clean}</a>${trailing}`;
  });

  // Restaurer les placeholders (images et liens Markdown)
  out = out.replace(/%%RT_PH_(\d+)%%/g, (_m, idxStr: string) => placeholders[Number(idxStr)] ?? '');
  return out;
}

/**
 * Convertit du Markdown canonique en HTML sûr pour le rendu / mode WYSIWYG / exports.
 */
export function markdownToHtml(md: string): string {
  const lines = md.replace(/\r\n/g, '\n').split('\n');
  const html: string[] = [];
  let inCodeBlock = false;
  let codeLang = '';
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
        codeLang = line.trim().slice(3).trim().toLowerCase();
        codeBuffer = [];
      } else {
        const blockText = codeBuffer.join('\n');
        if (codeLang === 'svg' && blockText.toLowerCase().includes('<svg')) {
          html.push(`<div class="rt-svg-embed">${sanitizeSvg(blockText)}</div>`);
        } else {
          html.push(`<pre><code>${escapeHtml(blockText)}</code></pre>`);
        }
        inCodeBlock = false;
        codeLang = '';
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
    .replace(/<div[^>]*class="rt-svg-embed"[^>]*>([\s\S]*?)<\/div>/gi, '\n```svg\n$1\n```\n')
    .replace(/<figure[^>]*>[\s\S]*?<img[^>]*src="([^"]+)"[^>]*alt="([^"]*)"[^>]*\/?>[\s\S]*?<\/figure>/gi, '\n![$2]($1)\n')
    .replace(/<img[^>]*src="([^"]+)"[^>]*alt="([^"]*)"[^>]*\/?>/gi, '![$2]($1)')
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
