# ADR-0005 : Déploiement Production Docker derrière Traefik (TLS) & Authelia (ForwardAuth)

- **Statut** : Accepté
- **Date** : 2026-12-06
- **Auteur** : Architecte IA (validé par le Responsable Technique)

## Contexte

Le serveur de production auto-hébergé exécute **Docker** avec **Traefik** (réseau externe `web`, entrypoint `websecure`, TLS Let's Encrypt `myresolver`) et **Authelia** en middleware `ForwardAuth`. Il est nécessaire de déployer Assistant R.T. de manière sécurisée, sans exposer PostgreSQL/Meilisearch/RustFS, et en préparant l'authentification par utilisateur pour le futur Sprint 9 (espaces invités isolés).

## Décision

1. **Conteneur applicatif unique (`infra/Containerfile.prod`)** :
   - Le serveur Rust **Axum** sert à la fois l'API (`/api/v1/*`) et le build statique **SvelteKit** (`STATIC_DIR=/app/static`) sur un seul port (`8080`).
   - Le frontend détecte automatiquement qu'il est servi en production (port `!= 5173`) et utilise `/api/v1` en URL relative : **même origine, zéro CORS, transmission transparente des cookies de session Authelia**.
2. **Authentification `ForwardAuth` native (`AUTH_MODE=forward_auth`)** :
   - Un middleware Axum lit les en-têtes standards injectés par Authelia (`Remote-User`, `Remote-Name`, `Remote-Email`, `Remote-Groups`).
   - En mode `forward_auth`, toute requête `/api/v1/*` sans `Remote-User` est rejetée en `401 Unauthorized` (sauf `/api/v1/health` pour les healthchecks internes).
   - L'endpoint `GET /api/v1/auth/me` expose l'identité courante au frontend (affichée dans la barre latérale) et servira de clé de cloisonnement au **Sprint 9** (multi-utilisateur / espaces invités).
3. **Isolation réseau stricte (`infra/compose.prod.yml`)** :
   - Seul le service `app` est rattaché au réseau externe `web` (Traefik).
   - `postgres`, `meilisearch`, `rustfs`, `ollama`, `whisper` et `vosk` restent confinés dans le réseau privé `internal` sans aucun port mappé sur l'hôte.

## Conséquences

- Déploiement en 1 commande (`docker compose -f infra/compose.prod.yml --env-file infra/.env.prod up -d --build`).
- Sécurité renforcée par défense en profondeur (TLS Traefik + SSO/2FA Authelia + vérification Rust `Remote-User` + isolation réseau).
- Base directe pour le **Sprint 9** (chaque `Remote-User` Authelia pourra disposer de son propre espace isolé).
