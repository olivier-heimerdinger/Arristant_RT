# ADR-0001 : Double Runtime — Exécutable Desktop (Tauri 2) et Webservice (Axum / Podman)

- **Statut** : Accepté
- **Date** : 2026-12-05
- **Auteur** : Architecte IA (validé par le Responsable Technique)

## Contexte

Le logiciel doit être utilisable au quotidien en local comme une application Desktop native (rapide, hors-ligne, accès direct aux fichiers et au microphone), mais aussi accessible à distance via navigateur lorsqu'on ne dispose pas de sa machine principale. Le `README.md` initial mentionnait *Rust + Wails 3*, or Wails repose sur Go et non sur Rust.

## Décision

Adopter une **Architecture Hexagonale (Ports & Adapters)** dans un **workspace Cargo Rust unique** alimentant **deux points d'entrée** et un **frontend SvelteKit unique** :

1. **Cœur métier partagé (`crates/core-domain`, `crates/core-application`)** : 100 % Rust pur, indépendant du transport et du stockage.
2. **Exécutable Desktop (`apps/desktop`)** : Construit avec **Tauri 2** (Rust natif + WebView système). Le frontend SvelteKit communique avec le cœur Rust via **Tauri IPC** (zéro latence réseau).
3. **Webservice auto-hébergé (`apps/server`)** : Serveur HTTP/WebSocket construit avec **Axum** (Rust), servant l'API REST et le build statique du frontend SvelteKit, déployé dans **Podman** (`infra/compose.yml`).
4. **Frontend unique (`apps/web`)** : SvelteKit + UIkit + Modern Normalize. Une couche d'abstraction TypeScript (`TransportClient`) détecte l'environnement d'exécution et bascule automatiquement entre `TauriTransport` et `HttpTransport`.

## Conséquences

### Positives
- Un seul cœur métier et une seule interface utilisateur à maintenir et tester.
- Zéro duplication de logique métier (calcul Gantt, génération IA, indexation, gestion des tickets).
- Déploiement souverain : binaire macOS/Linux/Windows d'un côté, conteneur Podman léger de l'autre.

### Points de vigilance
- Les contrats d'entrée/sortie (DTO sérialisés en JSON via `serde`) doivent rester strictement identiques entre les commandes Tauri et les routes REST Axum (générés/vérifiés par tests et documentés dans `docs/03_api/`).
- Le mode Webservice nécessitera une couche d'authentification (JWT / session) absente du mode Desktop mono-utilisateur.
