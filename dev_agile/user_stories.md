# User Stories — Assistant R.T.

Les User Stories sont organisées par **Épique** pour couvrir l'ensemble des besoins du Responsable Technique.

---

## Épique 1 — Socle Dual (Desktop Tauri + Webservice Axum/Podman)
- **US-01** : En tant que R.T., je veux lancer l'application en exécutable Desktop natif sur ma machine afin de travailler hors-ligne avec une réactivité immédiate.
- **US-02** : En tant que R.T., je veux accéder à la même application via un Webservice auto-hébergé (Podman) afin de piloter mon travail depuis n'importe quel poste.
- **US-03** : En tant que R.T., je veux que mes données soient persistées dans SQLite en local et dans PostgreSQL sur le serveur sans différence fonctionnelle.

## Épique 2 — Système de Notes (type OneNote) & Éditeur Hybride
- **US-04** : En tant que R.T., je veux organiser mes notes en Carnets → Sections (colorées) → Pages & Sous-pages pour structurer mes sujets techniques comme dans OneNote.
- **US-05** : En tant que R.T., je veux rédiger indifféremment en mode WYSIWYG ou Markdown brut et basculer de l'un à l'autre sans perte de mise en forme.
- **US-06** : En tant que R.T., je veux joindre des captures d'écran, schémas et PDF à mes notes et bénéficier d'une sauvegarde automatique.

## Épique 3 — Ticketing Rapide & Vue Kanban
- **US-07** : En tant que R.T., je veux créer un ticket en quelques secondes (raccourci clavier + templates Bug/Feature/Support/Dette) avec l'éditeur WYSIWYG/Markdown.
- **US-08** : En tant que R.T., je veux piloter mes tickets sur un tableau Kanban (colonnes personnalisables, drag & drop, limites WIP, filtres).
- **US-09** : En tant que R.T., je veux transformer une note (ou un extrait de note) en ticket en un clic tout en conservant le lien d'origine.

## Épique 4 — Documentation & Moteur de Recherche (Tantivy / Meilisearch)
- **US-10** : En tant que R.T., je veux maintenir une base documentaire structurée par projet/domaine, lisible et exportable en Markdown/PDF.
- **US-11** : En tant que R.T., je veux lancer une recherche instantanée (`Cmd+K`) sur toutes mes notes, documentations et tickets, tolérante aux fautes de frappe et filtrable par facettes (Tantivy en Desktop, Meilisearch en Webservice).

## Épique 5 — Planification Projet (type MS Project / Gantt)
- **US-12** : En tant que R.T., je veux visualiser mes tickets et jalons sur un diagramme de Gantt interactif (jour/semaine/mois) sans double saisie.
- **US-13** : En tant que R.T., je veux définir des dépendances (FS, SS, FF) entre tâches et visualiser automatiquement le chemin critique et les conflits de dates.

## Épique 6 — Dictée Vocale & Assistant IA
- **US-14** : En tant que R.T., je veux dicter mes notes ou tickets à la voix avec un moteur auto-hébergé (Whisper ou concurrent léger Sherpa-ONNX / Vosk).
- **US-15** : En tant que R.T., je veux générer automatiquement un ticket structuré ou une page de documentation/tutoriel à partir d'une note brute ou d'une dictée via l'IA (Ollama local ou OpenAI/Anthropic), avec aperçu avant validation.

## Épique 7 — Pilotage & Rapports R.T.
- **US-16** : En tant que R.T., je veux consulter un tableau de bord quotidien (tickets critiques, jalons proches, tâches en retard).
- **US-17** : En tant que R.T., je veux générer automatiquement des rapports de temps de développement et de support par projet/période.
