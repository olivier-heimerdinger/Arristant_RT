# PRD : Assistant R.T. (Poste de Pilotage Responsable Technique)

## 1. Vision du Projet

**Nom du projet :** Assistant R.T. (dépôt `NoteRust` / `Arristant_RT`)

**Concept :** Offrir à un **Responsable Technique** un poste de travail unique, rapide, souverain et hautement structuré combinant :
- La souplesse d'un **système de notes hiérarchique** (type Microsoft OneNote) ;
- La rigueur d'un outil de **ticketing et Kanban** ;
- La visibilité d'un outil de **planification projet** (type Microsoft Project / Gantt) ;
- La puissance d'une **base documentaire avec recherche instantanée** (type Meilisearch) ;
- La rapidité de la **dictée vocale** et de la **génération assistée par IA** (documentation et tickets).

**Exigence structurante (Dual Deployment) :** Le logiciel doit fonctionner aussi bien en **exécutable Desktop natif** (usage quotidien local, hors-ligne, zéro latence) qu'en **Webservice auto-hébergé via Podman** (accès depuis n'importe quel navigateur lorsque la machine principale n'est pas disponible), à partir d'un **cœur métier Rust unique**.

---

## 2. Fonctionnalités Clés

### 2.1. Système de Notes Hiérarchique (type OneNote)
- Organisation à 3+ niveaux : **Carnets (Notebooks)** → **Sections** (avec couleurs/icônes) → **Pages & Sous-pages**.
- Sauvegarde automatique temps réel, tags, liens internes bidirectionnels (`[[Nom de page]]`), gestion de pièces jointes (images, PDF, fichiers techniques).
- Historique de révisions léger pour éviter toute perte de contenu.

### 2.2. Éditeur Hybride WYSIWYG ↔ Markdown
- Composant d'édition unique réutilisé partout (Notes, Tickets, Documentation).
- **Bascule instantanée** entre mode **WYSIWYG** (mise en forme riche, barres d'outils, raccourcis `/`) et mode **Markdown brut** sans perte de formatage.
- Support natif : titres, tableaux, checklists, blocs de code avec coloration syntaxique, diagrammes Mermaid, callouts (info/warning/danger).

### 2.3. Ticketing Rapide & Vue Kanban
- Création ultra-rapide de tickets (raccourci clavier, templates : *Bug, Feature, Support, Dette Technique, Infra*).
- Attributs complets : statut, priorité, projet, assigné, tags, estimation, temps passé, échéance, liens vers des notes/documentations.
- **Vue Kanban** : colonnes personnalisables, drag & drop fluide, limites WIP, filtres multi-critères.
- Transformation en 1 clic d'une note ou d'une sélection de texte en ticket.

### 2.4. Vue Planification (type MS Project / Gantt)
- Diagramme de **Gantt interactif** alimenté directement par les projets et tickets (pas de double saisie).
- Échelles temporelles (jour, semaine, mois, trimestre), redimensionnement par glisser-déposer.
- Gestion des **jalons (milestones)**, **dépendances** entre tâches (*Fin→Début, Début→Début, Fin→Fin*) et pourcentage d'avancement.
- Calcul automatique du **chemin critique** et alerte visuelle en cas de conflit de dates.

### 2.5. Base Documentaire & Moteur de Recherche Full-Text
- Espace **Documentation** structuré par produit/domaine technique, avec table des matières automatique et export Markdown/PDF.
- **Recherche globale instantanée (`Cmd+K`)** couvrant Notes, Documentation et Tickets, avec tolérance aux fautes de frappe, filtres par facettes (type, projet, tag, date) et surlignage des extraits.
- **Double moteur via Port `SearchEngine`** :
  - **Tantivy** (moteur full-text Rust embarqué) pour le mode Desktop autonome ;
  - **Meilisearch** (conteneur Podman) pour le mode Webservice (et connectable optionnellement depuis le Desktop).

### 2.6. Dictée Vocale Auto-hébergée (STT)
- Capture audio directe depuis l'interface (note, ticket ou documentation) avec indicateur visuel d'enregistrement.
- **Double moteur auto-hébergé via Port `SpeechToText`** :
  - **Whisper** (`whisper-rs` / `whisper.cpp` en local ou `faster-whisper` en conteneur Podman) ;
  - **Concurrent auto-hébergé** : **Vosk** ou **Sherpa-ONNX** (ultra-léger, faible empreinte CPU/RAM, support français natif).

### 2.7. Assistant IA (Documentation & Ticketing)
- **Connecteur multi-fournisseurs** : **Ollama** (local / Privacy First), **OpenAI**, **Anthropic** (clés stockées hors dépôt via variables d'environnement ou trousseau système).
- Cas d'usage intégrés :
  - **Dictée / Notes brutes → Ticket structuré** (titre, contexte, étapes, critères d'acceptation, priorité suggérée) ;
  - **Notes techniques → Documentation / Tutoriel** formaté et prêt à publier ;
  - **Synthèse de projet / compte-rendu** et aide au diagnostic technique.
- **Validation humaine systématique** : aperçu / diff proposé avant toute création ou modification.

### 2.8. Tableau de Bord & Rapports R.T.
- Vue consolidée du quotidien : tickets critiques, jalons imminents, tâches en retard, notes récentes.
- Rapports automatiques des temps de développement et de support (export Markdown, CSV, PDF).

---

## 3. Architecture Technique (Clean Architecture / Hexagonale)

Le cœur métier est écrit en **Rust** et totalement découplé de l'interface, de la base de données et des services externes via des **Traits (Ports)**.

- **Frontend unique (`apps/web`)** : **SvelteKit** (TypeScript strict), **UIkit**, **Modern Normalize**. Une couche d'abstraction client (`TransportAdapter`) dialogue soit via **Tauri IPC** (Desktop), soit via **HTTP/REST + WebSocket** (Webservice).
- **Cœur Rust (`crates/core-domain`, `crates/core-application`)** : Entités métier unifiées, règles de gestion, calcul Gantt/chemin critique, cas d'usage.
- **Adaptateurs d'infrastructure (`crates/infra-*`)** :
  - `infra-db` : **SQLite** (Desktop) et **PostgreSQL** (Webservice) via `sqlx` ;
  - `infra-search` : **Tantivy** (Desktop) et **Meilisearch** (Webservice) ;
  - `infra-storage` : Système de fichiers local et **RustFS** (S3) ;
  - `infra-stt` : **Whisper** et **Vosk / Sherpa-ONNX** ;
  - `infra-ai` : **Ollama**, **OpenAI**, **Anthropic**.
- **Points d'entrée (`apps/`)** :
  - `apps/desktop` : Exécutable natif **Tauri 2** ;
  - `apps/server` : Serveur Web **Axum** + distribution Podman (`infra/compose.yml`).

> Voir les décisions détaillées dans `docs/02_architecture/adr/` et le modèle de données dans `docs/02_architecture/data_model.md`.

---

## 4. Gouvernance, Documentation & Qualité

- **Boucle Utilisateur (« Grand Testeur ») ↔ IA** :
  - Demandes déposées dans `important/todo/` et questions dans `important/questions/` ;
  - Rapports détaillés de réalisation et procédures de recette déposés dans `important/done/`.
- **Documentation continue obligatoire** : mise à jour à chaque incrément de `docs/guide_utilisateur.md`, `docs/02_architecture/`, `docs/03_api/`, `docs/04_deploiement/`, `docs/01_gestion_projet/historique.md` et `dev_agile/`.
- **Tests systématiques** : `cargo test` (domaine + SQLite/Postgres), `vitest` (frontend), `playwright` (E2E).
- **Git Flow** : branches `feature/*` / `bugfix/*` depuis `develop`, Conventional Commits, merge vers `main` uniquement pour les releases.

---

## 5. Évolutions Post-MVP

- **Synchronisation bidirectionnelle Desktop ↔ Webservice** (résolution de conflits sur SQLite ↔ PostgreSQL).
- **Serveur MCP (Model Context Protocol)** permettant à des agents IA externes d'interroger la documentation ou créer des tickets.
- **Connecteurs externes** (import/sync GitHub Issues, GitLab, Jira, calendrier CalDAV).
