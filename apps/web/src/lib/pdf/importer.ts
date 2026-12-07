export interface ExtractedPdfContent {
  title: string;
  suggestedKey: string;
  pageCount: number;
  markdown: string;
}

/**
 * Transforme le texte brut extrait page par page d'un PDF en Markdown structuré,
 * avec suggestion automatique de titre et de clé projet (2 à 8 lettres majuscules).
 */
export function structurePdfTextToMarkdown(
  filename: string,
  pagesText: string[]
): ExtractedPdfContent {
  const baseTitle = filename
    .replace(/\.pdf$/i, '')
    .replace(/[_-]+/g, ' ')
    .trim();

  const cleanedPages = pagesText
    .map((p) =>
      p
        .replace(/\r\n/g, '\n')
        .replace(/[ \t]+/g, ' ')
        .trim()
    )
    .filter((p) => p.length > 0);

  const firstNonEmptyLine = cleanedPages[0]?.split('\n')[0]?.trim() ?? '';
  const title =
    firstNonEmptyLine.length >= 4 && firstNonEmptyLine.length <= 90
      ? firstNonEmptyLine
      : baseTitle || 'Document importé depuis PDF';

  const lettersOnly = title
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[^a-zA-Z0-9]+/g, '')
    .toUpperCase();
  const suggestedKey = (lettersOnly.slice(0, 6) || 'PDF').padEnd(2, 'X');

  const mdLines: string[] = [`# ${title}`, '', `> Importé depuis \`${filename}\` (${pagesText.length} page${pagesText.length > 1 ? 's' : ''})`, ''];

  if (cleanedPages.length === 0) {
    mdLines.push('_Aucun texte extractible détecté (PDF scanné ou image uniquement)._');
  } else {
    cleanedPages.forEach((text, index) => {
      if (cleanedPages.length > 1) {
        mdLines.push(`## Page ${index + 1}`, '');
      }
      mdLines.push(text, '');
    });
  }

  return {
    title,
    suggestedKey,
    pageCount: pagesText.length,
    markdown: mdLines.join('\n').trim()
  };
}

/**
 * Extrait le texte de chaque page d'un fichier PDF côté client via `pdfjs-dist`.
 */
export async function extractTextFromPdfFile(file: File): Promise<ExtractedPdfContent> {
  const pdfjs = await import('pdfjs-dist');
  if (typeof window !== 'undefined' && pdfjs.GlobalWorkerOptions) {
    pdfjs.GlobalWorkerOptions.workerSrc = new URL(
      'pdfjs-dist/build/pdf.worker.min.mjs',
      import.meta.url
    ).toString();
  }

  const buffer = await file.arrayBuffer();
  const loadingTask = pdfjs.getDocument({ data: new Uint8Array(buffer) });
  const pdf = await loadingTask.promise;

  const pagesText: string[] = [];
  for (let pageNum = 1; pageNum <= pdf.numPages; pageNum++) {
    const page = await pdf.getPage(pageNum);
    const content = await page.getTextContent();
    const lines: string[] = [];
    let currentLine = '';

    for (const item of content.items) {
      if ('str' in item) {
        const chunk = item.str;
        currentLine += (currentLine && chunk ? ' ' : '') + chunk;
        if ('hasEOL' in item && item.hasEOL) {
          lines.push(currentLine.trim());
          currentLine = '';
        }
      }
    }
    if (currentLine.trim()) lines.push(currentLine.trim());
    pagesText.push(lines.filter(Boolean).join('\n'));
  }

  return structurePdfTextToMarkdown(file.name, pagesText);
}
