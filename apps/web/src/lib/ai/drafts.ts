import type { AiGeneratedDraft, AiGenerationMode } from '$lib/transport/client';

/**
 * Générateur structuré local (repli déterministe si Ollama / OpenAI / Anthropic n'est pas encore démarré).
 */
export function buildFallbackDraft(mode: AiGenerationMode, rawText: string): AiGeneratedDraft {
  const cleaned = rawText.trim();
  const firstSentence = cleaned.split(/[\n.!?]/)[0]?.trim() || 'Nouveau brouillon technique';
  const title = firstSentence.slice(0, 72);

  const lines = cleaned
    .split('\n')
    .map((l) => l.trim())
    .filter(Boolean);

  if (mode === 'ticket') {
    return {
      mode,
      suggested_title: title,
      provider: 'gabarit local (hors-ligne)',
      model: 'rule-based',
      content_md: [
        `# ${title}`,
        '',
        '## Contexte (issu de la dictée / note)',
        cleaned,
        '',
        '## Critères d’acceptation',
        ...lines.slice(0, 4).map((l) => `- [ ] ${l}`),
        '- [ ] Tests unitaires et recette validés',
        '',
        '## Plan technique',
        '- [ ] Analyse d’impact',
        '- [ ] Implémentation et documentation'
      ].join('\n')
    };
  }

  if (mode === 'doc') {
    return {
      mode,
      suggested_title: title,
      provider: 'gabarit local (hors-ligne)',
      model: 'rule-based',
      content_md: [
        `# ${title}`,
        '',
        '## 1. Objectif & Contexte',
        cleaned,
        '',
        '## 2. Prérequis',
        '- Accès à l’environnement cible',
        '- Outils configurés (Podman / Rust / Node)',
        '',
        '## 3. Procédure pas à pas',
        ...lines.map((l, idx) => `${idx + 1}. ${l}`),
        '',
        '## 4. Vérification',
        '- [ ] Contrôler les logs et l’état des services'
      ].join('\n')
    };
  }

  return {
    mode,
    suggested_title: `Synthèse — ${title}`,
    provider: 'gabarit local (hors-ligne)',
    model: 'rule-based',
    content_md: [
      `# Synthèse — ${title}`,
      '',
      '## Points clés',
      ...lines.map((l) => `- ${l}`),
      '',
      '## Actions à mener',
      '- [ ] Prioriser dans le Kanban',
      '- [ ] Planifier l’échéance dans le Gantt'
    ].join('\n')
  };
}
