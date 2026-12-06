# Sprint Actif — Sprint 9 Terminé (Espaces Invités Multi-Utilisateur — v1.1.0 sur `develop`)

## Bilan Global (Phases 0 à 9 Terminées)
- [x] **Phases 0 à 7** : Architecture Hexagonale Duale (Tauri 2 + Axum, SQLite + PostgreSQL, Tantivy + Meilisearch, Whisper + Vosk, Ollama/OpenAI/Anthropic), Notes OneNote, Éditeur Hybride WYSIWYG/Split/Markdown (URLs, Images coller/fichier, SVG, Exports MD/HTML/PDF), Kanban + Archives, Documentation + Cmd+K, Gantt + CPM, Dictée & IA, Dashboard R.T. + Rapports de temps, Colonnes rétractables.
- [x] **Sprint 8** : Packaging Production Docker multi-stage, Traefik TLS (`web`/`websecure`/`myresolver`) & Authelia `ForwardAuth`.
- [x] **Sprint 9** : Multi-utilisateur & **Espaces Invités isolés** (`workspaces`, provisioning auto par `Remote-User`, contrôle d'accès `X-Workspace-Id`, sélecteur d'espace + création `+ Invité`).

## Prochaine étape
- Recette globale sur votre serveur Docker (Traefik + Authelia), puis merge `develop` → `main` et tag **`v1.1.0`** dès votre feu vert !
