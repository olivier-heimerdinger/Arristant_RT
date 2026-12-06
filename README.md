# Assistant R.T. (Poste de Pilotage Responsable Technique)

[![GitHub license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Assistant R.T.** est un logiciel modulaire conçu pour offrir à un **Responsable Technique** une vue unifiée, rapide et souveraine de son travail quotidien : prise de notes hiérarchique, ticketing rapide, pilotage Kanban, planification type MS Project (Gantt), base documentaire indexée, dictée vocale et assistance IA.

Il est conçu dès l'origine selon une **Architecture Hexagonale (Ports & Adapters)** en **Rust + SvelteKit**, permettant de l'utiliser aussi bien comme **exécutable Desktop natif (hors-ligne)** que comme **Webservice auto-hébergé (Podman)** lorsque vous n'avez pas votre machine sous la main.

---

## Fonctionnalités Clés

- **Système de Notes (type OneNote)** : Hiérarchie Carnets → Sections → Pages & Sous-pages, pièces jointes et sauvegarde automatique.
- **Éditeur Hybride WYSIWYG ↔ Markdown** : Rédaction fluide avec bascule instantanée entre rendu enrichi et Markdown brut, partagé entre Notes, Tickets et Documentation.
- **Ticketing & Vue Kanban** : Création ultra-rapide de tickets (templates, checklists, priorités, suivi des temps), tableau Kanban interactif (drag & drop, filtres, limites WIP).
- **Planification (type MS Project / Gantt)** : Diagramme de Gantt interactif, jalons, dépendances (FS/SS/FF), avancement et chemin critique, synchronisé avec les tickets.
- **Base Documentaire & Recherche Full-Text** : Accès instantané (`Cmd+K`) à toutes les notes, documentations et tickets grâce à **Tantivy** (embarqué Desktop) et **Meilisearch** (Webservice / Podman).
- **Dictée Vocale Auto-hébergée** : Capture vocale et transcription locale via **Whisper** ou un moteur concurrent auto-hébergé (**Vosk** / **Sherpa-ONNX**).
- **Assistant IA (Documentation & Ticketing)** : Génération automatique de tickets structurés, tutoriels, procédures et comptes-rendus à partir de notes ou de dictées (**Ollama** local, **OpenAI** ou **Anthropic**).
- **Rapports R.T.** : Synthèse automatique des temps de développement, support et avancement projet.

---

## Stack Technique (Architecture Duale)

| Couche | Mode Desktop (Exécutable) | Mode Webservice (Auto-hébergé) |
| :--- | :--- | :--- |
| **Frontend** | SvelteKit + UIkit + Modern Normalize | SvelteKit + UIkit + Modern Normalize |
| **Runtime Backend** | **Tauri 2** (Rust) — IPC natif | **Axum** (Rust) — API REST/WS dans **Podman** |
| **Base de données** | **SQLite** (local-first) | **PostgreSQL** (Podman) |
| **Recherche Full-Text** | **Tantivy** (moteur Rust embarqué) | **Meilisearch** (Podman) |
| **Stockage Fichiers** | Système de fichiers local | **RustFS** (compatible S3) ou FS |
| **Dictée Vocale (STT)** | **Whisper** (`whisper-rs`) ou **Vosk / Sherpa-ONNX** | **faster-whisper** ou **Vosk** (Podman) |
| **Intelligence Artificielle** | **Ollama** (local) / API OpenAI / Anthropic | **Ollama** (Podman) / API OpenAI / Anthropic |

---

## Architecture du Dépôt

```text
/
├── dev_agile/                  # Pilotage Agile (PRD, User Stories, Backlog, Sprint actif)
├── docs/                       # Documentation technique et utilisateur
│   ├── 01_gestion_projet/      # Workflow GitHub, Prompt IA, Historique
│   ├── 02_architecture/        # ADR, Modèle de données (MCD/SQL), Architecture hexagonale
│   ├── 03_api/                 # Contrats IPC Tauri & spécifications OpenAPI
│   ├── 04_deploiement/         # Stack Podman, configuration, sauvegardes
│   └── guide_utilisateur.md    # Guide complet pour l'utilisateur final
├── important/                  # Boucle de collaboration Utilisateur (Grand Testeur) ↔ IA
│   ├── todo/                   # Demandes / tâches déposées en Markdown
│   ├── questions/              # Questions techniques ou fonctionnelles
│   └── done/                   # Rapports détaillés de réalisation & scénarios de recette
├── crates/                     # (Phase 1) Workspace Rust (domain, application, infra-*)
├── apps/                       # (Phase 1) Applications (web SvelteKit, desktop Tauri, server Axum)
└── infra/                      # (Phase 1) Fichiers Podman Compose et scripts d'environnement
```

---

## Documentation & Workflow

- **Produit** : [dev_agile/PRD.md](./dev_agile/PRD.md)
- **Guide Utilisateur** : [docs/guide_utilisateur.md](./docs/guide_utilisateur.md)
- **Décisions d'Architecture (ADR)** : [docs/02_architecture/adr/](./docs/02_architecture/adr/)
- **Workflow GitHub & Conventions** : [docs/01_gestion_projet/github_workflow.md](./docs/01_gestion_projet/github_workflow.md)
- **Prompt Système IA** : [docs/01_gestion_projet/ai_system_prompt.md](./docs/01_gestion_projet/ai_system_prompt.md)

---

## Licence

Ce projet est sous licence MIT — voir [LICENSE](./LICENSE).
