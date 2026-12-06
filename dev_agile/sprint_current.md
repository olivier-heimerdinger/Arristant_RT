# Sprint Actif — Sprint 7 Terminé (Release Candidate v1.0.0 sur `develop`)

## Bilan Complet (Phases 0 à 7 + Retours Recette)
Toutes les fonctionnalités cœur d'**Assistant R.T.** sont livrées, testées (`12/12` Vitest + build SvelteKit + backend Rust dual), documentées et poussées sur `origin/develop` :

- [x] **Phase 0** : Cadrage, ADR `0001`–`0004`, modèle de données unifié SQLite/PostgreSQL.
- [x] **Sprint 1** : Workspace Rust hexagonal, double runtime Tauri 2 + Axum, frontend SvelteKit + UIkit, stack Podman.
- [x] **Sprint 2** : Notes type OneNote (Carnets → Sections colorées → Pages/Sous-pages, révisions) & Éditeur Hybride WYSIWYG / Split / Markdown.
- [x] **Sprint 3** : Ticketing rapide (`{KEY}-N`, templates), Kanban drag & drop, limites WIP, temps passés, lien Note → Ticket.
- [x] **Sprint 4** : Base Documentaire `/docs`, Meilisearch HTTP + moteur embarqué Rust, palette globale `Cmd+K`.
- [x] **Sprint 5** : Planification MS Project / Gantt, dépendances FS/SS/FF/SF, détection cycles & conflits, chemin critique CPM.
- [x] **Sprint 6** : Dictée vocale auto-hébergée (Whisper / Vosk + live navigateur) & Assistant IA (Ollama / OpenAI / Anthropic).
- [x] **Sprint 7A & 7B** : URLs, Images (coller & fichier), SVG sanitisés, Exports `MD / HTML / PDF`, Dashboard R.T. + Rapports de temps MD/CSV, Archives Kanban (**REC-01**), + Tâche Gantt (**REC-03**), Colonnes rétractables (**REC-04**).

## Prochaines étapes (selon recette Grand Testeur)
- [ ] Recette globale sur `develop` et ajustements visuels (**REC-02**).
- [ ] Merge `develop` → `main` et tag `v1.0.0` après votre feu vert.
