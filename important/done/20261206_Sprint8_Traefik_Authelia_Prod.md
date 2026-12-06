# Compte-rendu — Sprint 8 : Déploiement Production Docker, Traefik (TLS) & Authelia (ForwardAuth)

- **Date** : 2026-12-06
- **Branche Git** : `feature/sprint-8-traefik-authelia` → mergée et poussée sur `origin/develop`
- **Statut** : Terminé (prêt pour déploiement serveur)

---

## 1. Ce qui a été fait

1. **Middleware Authelia `ForwardAuth` & Service SPA dans Axum (`apps/server/src/main.rs`)** :
   - Lecture des en-têtes `Remote-User`, `Remote-Name`, `Remote-Email`, `Remote-Groups`.
   - En mode `AUTH_MODE=forward_auth`, rejet `401 Unauthorized` de toute requête `/api/v1/*` non authentifiée (hors `/api/v1/health`).
   - Endpoint `GET /api/v1/auth/me` exposant l'identité courante au frontend (socle direct du Sprint 9 multi-utilisateur).
   - Service du build statique SvelteKit (`STATIC_DIR=/app/static`) avec fallback SPA `index.html` sur le même port `8080`.
2. **Adaptation Frontend (`apps/web`)** :
   - `resolveApiBaseUrl()` dans `client.ts` utilise automatiquement `/api/v1` (même origine, zéro CORS) en production derrière Traefik et conserve `http://localhost:8080/api/v1` en dev Vite `:5173`.
   - Affichage de l'utilisateur Authelia connecté en bas de la barre latérale (`+layout.svelte`).
3. **Stack Production Docker + Traefik + Authelia (`infra/`)** :
   - `infra/Containerfile.prod` : build multi-stage Node 22 + Rust 1.x → image finale Debian slim + healthcheck.
   - `infra/compose.prod.yml` : labels Traefik alignés sur votre configuration (`web`, `websecure`, `Host(\`${HOST}\`)`, `tls=true`, `certresolver=myresolver`, `middlewares=authelia@docker`) + réseau privé `internal` pour PostgreSQL, Meilisearch, RustFS, Ollama, Whisper, Vosk.
   - `infra/.env.prod.example` (avec `infra/.env.prod` ignoré par Git).
4. **Documentation** :
   - `docs/02_architecture/adr/0005-traefik-authelia-forward-auth.md`
   - `docs/04_deploiement/production_traefik_authelia.md`
   - Inscription du **Sprint 9 (Multi-Utilisateur & Espace Invité Isolé)** dans `dev_agile/backlog.md` et `dev_agile/sprint_current.md`.

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Vitest** | `npm --prefix apps/web test` | **PASS** — 12/12 tests passés |
| **Build Production SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré sans erreur |

---

## 3. Procédure de Déploiement sur votre Serveur Docker

1. `cp infra/.env.prod.example infra/.env.prod` puis éditer `HOST`, `AUTHELIA_MIDDLEWARE` et les mots de passe.
2. Lancer :
   ```sh
   docker compose -f infra/compose.prod.yml --env-file infra/.env.prod up -d --build
   ```
3. Ouvrir `https://<HOST>` : Authelia intercepte et authentifie, puis votre identité apparaît dans la barre latérale.
