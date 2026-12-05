# Compte-rendu — Phase 0 : Cadrage, Nettoyage & Fondations Documentaires

- **Date** : 2026-12-05
- **Branche Git** : `feature/phase-0-cadrage` (issue de `develop`)
- **Statut** : Terminé (prêt pour revue du Grand Testeur)

---

## 1. Ce qui a été fait

1. **Initialisation du Git Flow** :
   - Création de la branche d'intégration `develop` à partir de `main`.
   - Création de la branche de travail `feature/phase-0-cadrage`.
2. **Nettoyage du template hérité et réalignement complet sur Assistant R.T.** :
   - Suppression des anciennes références (*Secrétaire IA / Appwrite / facturation / Wails 3*) dans le `README.md`, le `PRD.md` et le prompt système IA.
3. **Formalisation des 4 décisions d'architecture (ADR) validées** :
   - **ADR-0001** : Double runtime Desktop (**Tauri 2**) + Webservice (**Axum / Podman**) partageant un cœur métier **Rust** et un frontend **SvelteKit** unique.
   - **ADR-0002** : Double persistance **SQLite** (Desktop) + **PostgreSQL** (Webservice) derrière des Traits Repository (`sqlx`), plus FS local / **RustFS** pour les pièces jointes.
   - **ADR-0003** : Double moteur de recherche **Tantivy** (embarqué Desktop) + **Meilisearch** (Podman / Webservice) derrière le port `SearchEngine`.
   - **ADR-0004** : Dictée vocale auto-hébergée (**Whisper** + concurrent léger **Sherpa-ONNX / Vosk**) et connecteur IA multi-fournisseurs (**Ollama** local + **OpenAI / Anthropic**).
4. **Conception du Modèle de Données Unifié** :
   - Schéma relationnel portable SQLite/PostgreSQL reliant Notes (Carnets/Sections/Pages), Documentation, Tickets, Kanban, Gantt (dépendances & jalons), Temps passés, Tags et Pièces jointes.
5. **Initialisation Agile & Guide Utilisateur** :
   - Création des 17 User Stories, du Backlog produit découpé en 7 phases, du Sprint 0/1 et de la structure du `docs/guide_utilisateur.md`.

---

## 2. Comment c'est fait (Fichiers créés ou mis à jour)

| Fichier | Rôle |
| :--- | :--- |
| `README.md` | Présentation officielle d'Assistant R.T., stack duale et arborescence cible |
| `dev_agile/PRD.md` | Spécification produit complète et architecture hexagonale |
| `dev_agile/user_stories.md` | 17 User Stories réparties en 7 Épiques |
| `dev_agile/backlog.md` | Backlog priorisé des Phases 0 à 7 |
| `dev_agile/sprint_current.md` | Suivi du Sprint 0 et contenu du Sprint 1 à venir |
| `docs/01_gestion_projet/ai_system_prompt.md` | Règles d'ingénierie et de documentation pour l'IA |
| `docs/02_architecture/adr/0001-dual-runtime-tauri-axum.md` | ADR Double Runtime (Tauri 2 + Axum/Podman) |
| `docs/02_architecture/adr/0002-dual-persistence-sqlite-postgres.md` | ADR Double Base de données (SQLite + PostgreSQL) |
| `docs/02_architecture/adr/0003-dual-search-tantivy-meilisearch.md` | ADR Double Recherche (Tantivy + Meilisearch) |
| `docs/02_architecture/adr/0004-self-hosted-stt-whisper-and-alternative.md` | ADR Dictée Vocale auto-hébergée & IA |
| `docs/02_architecture/data_model.md` | Modèle de données unifié (MCD Mermaid + tables + schéma d'index) |
| `docs/guide_utilisateur.md` | Structure initiale du manuel utilisateur (v0.1.0) |
| `docs/01_gestion_projet/historique.md` | Traçabilité de la Phase 0 |

---

## 3. Scénario de Recette (Pour le Grand Testeur)

1. Relire les 4 ADR dans `docs/02_architecture/adr/` pour confirmer que les choix techniques correspondent exactement à votre cible.
2. Vérifier le modèle de données dans `docs/02_architecture/data_model.md` (notamment les champs communs Tickets / Kanban / Gantt).
3. Parcourir `dev_agile/backlog.md` et ajuster l'ordre des priorités si besoin (en déposant un fichier dans `important/todo/` ou directement dans le chat).
4. Une fois validé, donner le feu vert pour démarrer le **Sprint 1 (Socle Technique Rust + SvelteKit + Tauri 2 + Axum + Podman)**.
