import type { Priority, TicketType } from '$lib/transport/client';

export interface TicketTemplate {
  id: string;
  label: string;
  ticket_type: TicketType;
  default_priority: Priority;
  body_md: string;
}

export const TICKET_TEMPLATES: TicketTemplate[] = [
  {
    id: 'bug',
    label: 'Bug / Incident',
    ticket_type: 'bug',
    default_priority: 'high',
    body_md: [
      '## Contexte & Symptôme',
      '- Environnement : ',
      '- Impact utilisateur : ',
      '',
      '## Étapes de reproduction',
      '1. ',
      '2. ',
      '',
      '## Piste de résolution / Correctif',
      '- [ ] Identifier la cause racine',
      '- [ ] Ajouter un test de non-régression'
    ].join('\n')
  },
  {
    id: 'feature',
    label: 'Fonctionnalité',
    ticket_type: 'feature',
    default_priority: 'medium',
    body_md: [
      '## Besoin métier',
      'En tant que ..., je souhaite ... afin de ...',
      '',
      '## Critères d’acceptation',
      '- [ ] Critère 1',
      '- [ ] Critère 2',
      '- [ ] Documentation mise à jour'
    ].join('\n')
  },
  {
    id: 'support',
    label: 'Support Technique',
    ticket_type: 'support',
    default_priority: 'medium',
    body_md: [
      '## Demande / Équipe concernée',
      '- Demandeur : ',
      '- Service : ',
      '',
      '## Actions menées',
      '- [ ] Diagnostic',
      '- [ ] Retour utilisateur validé'
    ].join('\n')
  },
  {
    id: 'tech_debt',
    label: 'Dette Technique / Infra',
    ticket_type: 'tech_debt',
    default_priority: 'low',
    body_md: [
      '## Constat technique',
      '',
      '## Plan de refactoring / migration',
      '- [ ] Étape 1',
      '- [ ] Vérification des performances'
    ].join('\n')
  }
];
