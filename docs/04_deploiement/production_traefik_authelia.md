# Guide de Déploiement Production — Docker, Traefik (TLS) & Authelia

Ce guide explique comment déployer **Assistant R.T.** sur votre serveur Docker derrière **Traefik** et **Authelia** (`ForwardAuth`).

---

## 1. Architecture Réseau & Sécurité

```mermaid
flowchart LR
    Browser["Navigateur (HTTPS)"] --> Traefik["Traefik (websecure / TLS myresolver)"]
    Traefik -->|"ForwardAuth"| Authelia["Authelia (SSO / 2FA)"]
    Traefik -->|"Remote-User, Remote-Email, Remote-Groups"| App["assistant_rt_app (Port 8080)\nSvelteKit + API Rust Axum"]
    subgraph Internal["Réseau Docker privé (internal — non exposé)"]
        PG["PostgreSQL 17"]
        Meili["Meilisearch"]
        RustFS["RustFS (S3)"]
        AI["Ollama / Whisper / Vosk (optionnels)"]
    end
    App --> PG
    App --> Meili
    App --> RustFS
    App --> AI
```

- **Seul `app` est connecté au réseau externe `web`** de Traefik.
- **PostgreSQL, Meilisearch, RustFS, Ollama et Whisper** n'exposent aucun port sur l'hôte.
- En mode `AUTH_MODE=forward_auth`, Axum vérifie la présence de l'en-tête `Remote-User` injecté par Authelia sur toute l'API (`/api/v1/*`, hors `/api/v1/health`).

---

## 2. Configuration sur votre Serveur

1. **Cloner ou mettre à jour le dépôt** sur le serveur :
   ```sh
   git clone -b develop https://github.com/olivier-heimerdinger/Arristant_RT.git
   cd Arristant_RT
   ```
2. **Créer et remplir `infra/.env.prod`** :
   ```sh
   cp infra/.env.prod.example infra/.env.prod
   nano infra/.env.prod
   ```
   Renseignez impérativement :
   - `PROJECT_NAME` (ex. `assistant_rt`)
   - `HOST` (ex. `rt.votre-domaine.fr`)
   - `TRAEFIK_CERTRESOLVER` (ex. `myresolver`)
   - `AUTHELIA_MIDDLEWARE` : le nom exact de votre middleware Authelia dans Traefik (ex. `authelia@docker` ou `authelia@file`)
   - Des mots de passe forts pour `POSTGRES_PASSWORD`, `MEILI_MASTER_KEY` (>= 16 caractères) et `RUSTFS_SECRET_KEY`.

3. **Vérifier le middleware Traefik ForwardAuth d'Authelia** :
   Dans la configuration de votre conteneur Authelia (ou fichier dynamique Traefik), assurez-vous que les en-têtes suivants sont bien transmis :
   ```yaml
   - traefik.http.middlewares.authelia.forwardauth.authResponseHeaders=Remote-User,Remote-Groups,Remote-Name,Remote-Email
   ```
   Et dans `configuration.yml` d'Authelia (`access_control.rules`) :
   ```yaml
   - domain: "rt.votre-domaine.fr"
     policy: two_factor   # ou one_factor selon votre politique
   ```

---

## 3. Lancement en Production

### Socle complet (App + PostgreSQL + Meilisearch + RustFS)
```sh
docker compose -f infra/compose.prod.yml --env-file infra/.env.prod up -d --build
```

### Avec IA locale (Ollama) et Dictée Vocale (Whisper)
```sh
docker compose -f infra/compose.prod.yml --env-file infra/.env.prod --profile ai --profile stt up -d --build
# Télécharger le modèle Ollama une première fois :
docker exec -it assistant_rt_ollama ollama pull llama3.2
```

### Vérification
1. Ouvrez `https://rt.votre-domaine.fr` : Authelia vous demande de vous authentifier.
2. Une fois connecté, votre nom / identifiant `Authelia (<username>)` s'affiche en bas de la barre latérale gauche.
3. Vérifiez `https://rt.votre-domaine.fr/api/v1/auth/me` : doit retourner `"authenticated": true` avec votre `username`, `email` et `groups`.

---

## 4. Mise à jour & Sauvegarde

- **Mise à jour** :
  ```sh
  git pull origin develop
  docker compose -f infra/compose.prod.yml --env-file infra/.env.prod up -d --build --force-recreate app
  ```
- **Sauvegarde PostgreSQL** :
  ```sh
  docker exec assistant_rt_postgres pg_dump -U assistant_rt assistant_rt > backup_$(date +%Y%m%d).sql
  ```
