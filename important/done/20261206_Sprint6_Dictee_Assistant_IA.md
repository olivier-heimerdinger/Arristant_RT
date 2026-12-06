# Compte-rendu — Sprint 6 : Dictée Vocale Auto-hébergée & Assistant IA

- **Date** : 2026-12-06
- **Branche Git** : `feature/sprint-6-voice-ai` (issue de `develop`, poussée sur `origin`)
- **Statut** : Terminé (prêt pour recette du Grand Testeur)

---

## 1. Ce qui a été fait

1. **Connecteurs IA Multi-fournisseurs (`crates/infra-ai`)** :
   - **`OllamaAiAdapter`** (local / Podman — Privacy First par défaut).
   - **`OpenAiAdapter`** (`/v1/chat/completions`, activé si `OPENAI_API_KEY` est défini).
   - **`AnthropicAdapter`** (`/v1/messages`, activé si `ANTHROPIC_API_KEY` est défini).
2. **Connecteurs Dictée Vocale Auto-hébergés (`crates/infra-stt`)** :
   - **`WhisperSttAdapter`** : upload multipart vers `/v1/audio/transcriptions` (compatible `speaches` / `faster-whisper` dans `infra/compose.yml`).
   - **`SherpaVoskSttAdapter`** : concurrent auto-hébergé léger (Vosk / Sherpa-ONNX) activable via `STT_PROVIDER=vosk`.
3. **Service Applicatif & Endpoints (`AiAssistantService`)** :
   - Prompts spécialisés Responsable Technique pour **Ticket**, **Documentation / Tutoriel** et **Synthèse / Actions** (`crates/core-application/src/ai.rs`).
   - Exposé sur **Axum** (`POST /api/v1/ai/generate`, `POST /api/v1/stt/transcribe`) et **Tauri 2** (`ai_generate`, `stt_transcribe`).
4. **Atelier Dictée & Assistant IA (`/ai`)** :
   - `apps/web/src/routes/ai/+page.svelte` :
     - **🎙️ Dicter (Navigateur fr-FR)** (Web Speech API temps réel) et **🔴 Audio → Whisper / Vosk** (`MediaRecorder` → backend Rust).
     - Génération de brouillon avec **prévisualisation et édition** dans `HybridEditor` (repli local déterministe si Ollama n'est pas encore lancé).
     - Publication en 1 clic : **→ Créer Ticket Kanban**, **→ Publier dans Documentation**, **→ Enregistrer en Note**.
5. **Backlog Recette** :
   - Ajout de **REC-03** (*ajouter directement une tâche depuis le diagramme de Gantt*) dans `dev_agile/backlog.md`.

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Vitest (IA + CPM + Markdown + TransportClient)** | `npm --prefix apps/web test` | **PASS** — 9/9 tests passés |
| **Build Production SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré sans erreur |

---

## 3. Scénario de Recette (Pour le Grand Testeur)

1. *(Avec Podman)* Reconstruire et recréer `server` (et optionnellement démarrer Ollama + Whisper avec `--profile ai --profile stt`) :
   ```sh
   podman compose -f infra/compose.yml --env-file infra/.env build server
   podman compose -f infra/compose.yml --env-file infra/.env up -d --force-recreate server
   ```
2. Ouvrir `http://localhost:5173` → cliquer sur **Dictée & Assistant IA**.
3. Cliquer sur **🎙️ Dicter (Navigateur fr-FR)** (ou saisir des notes techniques brutes), puis cliquer sur **Générer un Ticket structuré** ou **Rédiger une Documentation / Tuto**.
4. Ajuster le texte dans l'éditeur **WYSIWYG / Split / Markdown**, puis tester **→ Créer Ticket Kanban** et **→ Publier dans Documentation**.
