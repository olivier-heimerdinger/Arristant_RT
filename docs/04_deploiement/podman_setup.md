# Guide de Déploiement & Développement (Desktop & Podman)

Ce document explique comment lancer **Assistant R.T.** dans ses deux modes : **Exécutable Desktop (Tauri 2)** et **Webservice auto-hébergé (Podman)**.

---

## 1. Prérequis

- **Node.js** (`>= 20`) et **npm** — pour le frontend SvelteKit (`apps/web`).
- **Podman** (`>= 5.0`) — pour la stack Webservice auto-hébergée (`PostgreSQL`, `Meilisearch`, `RustFS`, `Ollama`, `Whisper` / `Vosk`).
- **Rust (`rustup` / `cargo`)** — pour compiler en local le workspace Rust et l'exécutable Desktop **Tauri 2** :
  ```sh
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

---

## 2. Mode Webservice Auto-hébergé (Podman)

1. Créez le fichier d'environnement local (non versionné) :
   ```sh
   cp infra/.env.example infra/.env
   ```
2. Démarrez la stack de base (`PostgreSQL`, `Meilisearch`, `RustFS`, `server` Axum) :
   ```sh
   podman compose -f infra/compose.yml --env-file infra/.env up -d --build
   ```
3. *(Optionnel)* Activez les profils **IA locale (Ollama)** et **Dictée vocale (Whisper ou Vosk)** :
   ```sh
   # Avec Ollama + Whisper
   podman compose -f infra/compose.yml --env-file infra/.env --profile ai --profile stt up -d

   # Avec le concurrent STT ultra-léger Vosk
   podman compose -f infra/compose.yml --env-file infra/.env --profile stt-alt up -d
   ```
4. Vérifiez l'API :
   ```sh
   curl http://localhost:8080/api/v1/health
   ```

---

## 3. Mode Frontend Développement (SvelteKit)

```sh
cd apps/web
npm install
npm run dev
# Interface disponible sur http://localhost:5173
```

Tests unitaires frontend :
```sh
cd apps/web
npm test
```

---

## 4. Mode Exécutable Desktop (Tauri 2 — Local-first SQLite + Tantivy)

Une fois `cargo` installé :
```sh
cargo install tauri-cli --version "^2"
cd apps/desktop
cargo tauri dev      # Mode développement
cargo tauri build    # Génère l'exécutable natif (.app / .dmg / .AppImage / .exe)
```

Tests backend Rust (domaine + applicatif + SQLite in-memory) :
```sh
cargo test --workspace
```
