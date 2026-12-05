# Sprint Actif — Sprint 1 (Socle Technique & Infrastructure) → Préparation Sprint 2

## Objectif du Sprint 1 (Terminé — Prêt pour recette)
Mettre en place l'architecture hexagonale complète (Rust + SvelteKit + Tauri 2 + Axum + SQLite/PostgreSQL + Podman) avec une première tranche verticale fonctionnelle (État des services + CRUD Projets).

### DONE (Sprint 1)
- [x] **P1-01** : Workspace Cargo Rust hexagonal (`core-domain`, `core-application`, `infra-db`, `infra-search`, `infra-storage`, `infra-stt`, `infra-ai`).
- [x] **P1-02** : Frontend SvelteKit + TypeScript strict + UIkit + Modern Normalize + `TransportClient` dual (`apps/web`).
- [x] **P1-03** : Points d'entrée `apps/server` (Axum REST) et `apps/desktop` (Tauri 2 IPC) partageant le même cœur Rust.
- [x] **P1-04** : Migrations SQL initiales SQLite et PostgreSQL (`crates/infra-db/migrations/`) + tests unitaires et d'intégration.
- [x] **P1-05** : Stack Podman (`infra/compose.yml`, `infra/Containerfile.server`, `infra/.env.example`) + documentation `docs/04_deploiement/podman_setup.md` et `docs/03_api/api_contract.md`.
- [x] **P1-06** : Shell UI principal (sidebar, thème Système/Clair/Sombre, Dashboard R.T., CRUD Projets) + mise à jour `docs/guide_utilisateur.md`.

---

## Prochain Sprint — Sprint 2 : Système de Notes (type OneNote) & Éditeur Hybride WYSIWYG / Markdown
- [ ] **P2-01** : CRUD complet Carnets → Sections → Pages & Sous-pages (Rust + SQLite/PostgreSQL + UI).
- [ ] **P2-02** : Éditeur hybride **WYSIWYG ↔ Markdown** (Tiptap + sérialisation Markdown bidirectionnelle).
- [ ] **P2-03** : Sauvegarde automatique, historique de révisions et pièces jointes (`BlobStorage`).
