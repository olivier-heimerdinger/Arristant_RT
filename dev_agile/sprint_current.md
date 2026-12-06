# Sprint Actif — Sprint 8 Terminé (Production Traefik + Authelia) → Préparation Sprint 9

## Objectif du Sprint 8 (Terminé — Poussé sur `develop`)
Permettre le déploiement souverain d'**Assistant R.T.** sur un serveur Docker derrière **Traefik (TLS)** et **Authelia (`ForwardAuth`)** avec un conteneur applicatif tout-en-un et isolation réseau stricte.

### DONE (Sprint 8)
- [x] **P8-01** : Service statique SvelteKit depuis `apps/server` (`ServeDir` + fallback `index.html`) et URL API relative `/api/v1` en production (zéro CORS).
- [x] **P8-02** : Middleware `forward_auth_middleware` dans Axum (`AUTH_MODE=forward_auth`, lecture `Remote-User`/`Remote-Name`/`Remote-Email`/`Remote-Groups`), endpoint `GET /api/v1/auth/me` et affichage utilisateur dans la sidebar.
- [x] **P8-03** : `infra/Containerfile.prod`, `infra/compose.prod.yml` (labels Traefik + middleware Authelia + réseau `web` + réseau `internal`), `infra/.env.prod.example`.
- [x] **P8-04** : ADR-0005, `docs/04_deploiement/production_traefik_authelia.md`, `important/done/20261206_Sprint8_Traefik_Authelia_Prod.md`.

---

## Prochain Sprint — Sprint 9 : Multi-Utilisateur & Espace Invité Isolé
- [ ] **P9-01** : Tables `workspaces` / `workspace_members` liées à `Remote-User` (Authelia) + création automatique d'un espace personnel isolé pour chaque nouvel invité connecté.
- [ ] **P9-02** : Cloisonnement complet (`workspace_id`) sur Projets, Carnets, Pages, Tickets, Gantt et Recherche (Meilisearch / Tantivy).
- [ ] **P9-03** : Sélecteur d'espace et gestion des invitations / rôles (Admin R.T. vs Invité).
