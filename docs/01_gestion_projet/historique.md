# Historique des Actions

Ce fichier trace les actions majeures effectuées par l'IA sur le projet pour permettre un suivi et une reconstitution de l'historique.

## 2026-02-28

### Traitement des fichiers du dossier `important`
- **Action** : Récupération des définitions de rôles et des tâches de refactoring.
- **Fichiers traités** :
    - `important/questions/20260225_Roles.md` -> Intégré dans `docs/02_architecture/roles.md`
    - `important/todo/20260225_Refactoring.md` -> Intégré dans `dev_agile/backlog.md`
- **Action** : Adoption du Git Flow officiel.
- **Détails** : Création de la branche `develop`. Toutes les futures modifications passeront par des branches `feature/` ou `bugfix/` avant d'être mergées dans `develop`, puis `main`.

## 2026-12-05

### Phase 0 — Cadrage, Nettoyage & Fondations Documentaires (`feature/phase-0-cadrage`)
- **Action** : Réalignement complet du dépôt sur **Assistant R.T.** (poste de pilotage Responsable Technique) avec architecture hexagonale duale (Desktop Tauri 2 + Webservice Axum/Podman, SQLite + PostgreSQL, Tantivy + Meilisearch, Whisper + Sherpa-ONNX/Vosk, Ollama/OpenAI/Anthropic).
- **Livrables** :
  - Mise à jour de `README.md`, `dev_agile/PRD.md`, `docs/01_gestion_projet/ai_system_prompt.md`.
  - Création des ADR `0001` à `0004` (`docs/02_architecture/adr/`) et du modèle de données unifié (`docs/02_architecture/data_model.md`).
  - Initialisation de `dev_agile/user_stories.md`, `dev_agile/backlog.md`, `dev_agile/sprint_current.md` et `docs/guide_utilisateur.md`.
  - Création du rapport de livraison `important/done/20261205_Phase0_Cadrage_Architecture.md`.
