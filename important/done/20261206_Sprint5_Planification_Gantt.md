# Compte-rendu — Sprint 5 : Vue Planification Projet (MS Project / Gantt)

- **Date** : 2026-12-06
- **Branche Git** : `feature/sprint-5-gantt` (issue de `develop`, poussée sur `origin`)
- **Statut** : Terminé (prêt pour recette du Grand Testeur)

---

## 1. Ce qui a été fait

1. **Moteur Rust de Planification (`crates/core-application/src/gantt.rs`)** :
   - Gestion des dépendances `TaskDependency` (`FS`, `SS`, `FF`, `SF` + `lag_minutes`).
   - **Détection de cycles (DFS)** : empêche toute dépendance circulaire (`A → B → A`).
   - **Calcul du Chemin Critique (CPM)** : tri topologique (Kahn) + plus long chemin pondéré par les durées réelles ou estimées.
   - **Détection automatique des conflits de dates** (ex. un successeur FS démarrant avant la fin de son prédécesseur).
2. **Persistance Duale & Endpoints** :
   - Implémentation de `list_dependencies`, `create_dependency`, `delete_dependency` dans `SqliteTicketRepository` et `PostgresTicketRepository`.
   - Exposition identique sur **Axum** (`GET /api/v1/gantt`, `POST /api/v1/gantt/dependencies`, `DELETE /api/v1/gantt/dependencies/{id}`) et **Tauri 2** (`get_gantt_schedule`, `create_task_dependency`, `delete_task_dependency`).
3. **Vue Interactive MS Project / Gantt (`/gantt`)** :
   - `apps/web/src/routes/gantt/+page.svelte` : tableau MS Project (Code, Titre, Date Début, Date Fin, `%` d'avancement) synchronisé directement avec les tickets Kanban + frise chronologique (2 semaines / 1 mois / Trimestre).
   - Ajout rapide de **Jalons (◆)**, coloration rouge du **chemin critique**, bandeau d'alertes pour les **conflits de dates**, et panneau de gestion des **dépendances**.
   - Calcul CPM côté client (`apps/web/src/lib/gantt/cpm.ts`) + tests unitaires Vitest (`cpm.test.ts`).
4. **Documentation** :
   - Mise à jour de `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v0.6.0`), `dev_agile/backlog.md`, `dev_agile/sprint_current.md`, `docs/01_gestion_projet/historique.md`.

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Vitest (CPM + Markdown + TransportClient)** | `npm --prefix apps/web test` | **PASS** — 7/7 tests passés |
| **Build Production SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré sans erreur |

---

## 3. Scénario de Recette (Pour le Grand Testeur)

1. *(Avec Podman)* Reconstruire et recréer le conteneur `server` :
   ```sh
   podman compose -f infra/compose.yml --env-file infra/.env build server
   podman compose -f infra/compose.yml --env-file infra/.env up -d --force-recreate server
   ```
2. Ouvrir `http://localhost:5173` → cliquer sur **Planification (Gantt)**.
3. Définir des dates **Début / Fin** sur 2 tickets, ajouter un **Jalon (◆)** et tester les échelles **2 sem. / 1 mois / Trimestre**.
4. Créer une dépendance **Fin → Début (FS)** entre deux tâches :
   - Vérifier la mise en évidence rouge du **chemin critique**.
   - Mettre volontairement la date de début du successeur avant la fin du prédécesseur : vérifier l'apparition immédiate du bandeau **Conflits de planification détectés**.
   - Tenter de créer une boucle inverse (`B → A` alors que `A → B` existe) : vérifier le rejet propre.
