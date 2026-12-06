# Compte-rendu — Sprint 7B : Dashboard R.T., Rapports de Temps, Retours Recette & Colonnes Rétractables (v1.0.0 RC)

- **Date** : 2026-12-06
- **Branche Git** : `feature/sprint-7b-dashboard-recette` → mergée et poussée sur `origin/develop`
- **Statut** : Terminé (prêt pour recette globale v1.0.0)

---

## 1. Ce qui a été fait

1. **Archives Kanban & Restauration (`REC-01`)** :
   - Ajout de `list_archived_tickets` et `restore_ticket` dans `core-domain`, `core-application`, `infra-db` (SQLite & PostgreSQL), Axum (`GET /api/v1/tickets/archived`, `POST /api/v1/tickets/{id}/restore`) et Tauri 2.
   - Panneau **Archives (N)** dans `/kanban` affichant le badge `Archivé` et un bouton **Restaurer** en 1 clic.
2. **Ajout direct d'une tâche depuis le Gantt (`REC-03`)** :
   - Formulaire **+ Tâche** directement en haut de `/gantt` (titre, date début, date fin, priorité) synchronisé immédiatement avec le Kanban et le calcul du chemin critique.
3. **Colonnes de gauche rétractables (`REC-04`)** :
   - **Menu principal** (`+layout.svelte`) : bouton **`◀`** pour masquer la sidebar (mémorisé dans `localStorage`), rouvrable via **`☰ Menu`**.
   - **Notes (`/notes`)** : bouton **`◀ Plein écran` / `▶ Carnets`** pour masquer les 2 colonnes Carnets/Sections et Pages.
   - **Documentation (`/docs`)** : boutons **`◀ Domaines`** et **`Sommaire ▶`** pour masquer indépendamment la navigation gauche et le sommaire droit.
4. **Tableau de Bord R.T. & Rapports de Temps (`/`)** :
   - 5 cartes KPIs consolidées (Projets actifs, Tickets ouverts, Priorité Haute/Critique, Tâches en retard, Jalons à venir).
   - Agrégation automatique des temps saisis par catégorie (*Développement, Support, Architecture, Réunions, Documentation*) + boutons **Exporter Rapport `.md`** et **Exporter CSV**.
   - Libellé clarifié `Préfixe tickets (ex: INFRA)`.
5. **Documentation finale (`v1.0.0`)** :
   - `docs/guide_utilisateur.md` complet (`v1.0.0`), `docs/03_api/api_contract.md`, `dev_agile/backlog.md`, `dev_agile/sprint_current.md`, `docs/01_gestion_projet/historique.md`.

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Vitest** | `npm --prefix apps/web test` | **PASS** — 12/12 tests passés |
| **Build Production SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré sans erreur |

---

## 3. Scénario de Recette Globale (v1.0.0)

1. Reconstruire et recréer le conteneur `server` Podman :
   ```sh
   podman compose -f infra/compose.yml --env-file infra/.env build server
   podman compose -f infra/compose.yml --env-file infra/.env up -d --force-recreate server
   ```
2. Sur **http://localhost:5173** :
   - Vérifier les **KPIs** et le **Rapport des Temps** (tester **Exporter Rapport .md** et **Exporter CSV**).
   - Tester le bouton **`◀`** sur le menu latéral gauche, **`◀ Plein écran`** dans `/notes`, et **`◀ Domaines`** / **`Sommaire ▶`** dans `/docs`.
   - Dans `/kanban`, archiver un ticket puis ouvrir **Archives (N)** et cliquer sur **Restaurer**.
   - Dans `/gantt`, créer une tâche directement via la barre **+ Tâche**.
3. Une fois validé, nous pourrons merger `develop` → `main` et poser le tag **`v1.0.0`** !
