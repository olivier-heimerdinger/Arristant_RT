# Compte-rendu — Sprint 3 : Ticketing Rapide, Vue Kanban & Suivi des Temps

- **Date** : 2026-12-06
- **Branche Git** : `feature/sprint-3-ticketing-kanban` (issue de `develop`)
- **Statut** : Terminé (prêt pour recette du Grand Testeur)

---

## 1. Ce qui a été fait

1. **Cœur Rust & Persistance Duale (SQLite + PostgreSQL)** :
   - Ajout du Port `TicketRepository` dans `crates/core-domain/src/ports/repositories.rs` (Colonnes Kanban, Tickets, Temps passés).
   - Création de `TicketService` (`crates/core-application/src/tickets.rs`) :
     - Création automatique des 5 colonnes Kanban standards (*Backlog, À faire, En cours, Revue, Terminé*) à la première ouverture d'un projet ;
     - Numérotation automatique des tickets selon la clé projet (`INFRA-1`, `INFRA-2`, `RT-1`…) ;
     - Gestion du cycle de vie (`create`, `update`, `soft_delete`) et saisie des temps (`log_time`, `list_time_entries`).
   - Implémentation des adaptateurs `SqliteTicketRepository` et `PostgresTicketRepository` (`crates/infra-db/src/`).
   - Exposition identique sur **Axum** (`apps/server/src/main.rs`) et **Tauri 2** (`apps/desktop/src-tauri/src/lib.rs`).
2. **Frontend SvelteKit — Vue Kanban & Ticketing (`/kanban`)** :
   - Extension de `TransportClient` (`apps/web/src/lib/transport/client.ts`) et création de `TicketsRepositoryFacade` (`apps/web/src/lib/tickets/store.ts`).
   - Templates rapides dans `apps/web/src/lib/tickets/templates.ts` (*Bug / Incident*, *Fonctionnalité*, *Support Technique*, *Dette Technique*).
   - Tableau Kanban interactif (`apps/web/src/routes/kanban/+page.svelte`) :
     - Sélecteur de projet, filtres (texte, priorité, type), ajout de colonne personnalisée ;
     - Glisser-déposer (drag & drop) entre colonnes, alertes de dépassement WIP, mise à `100%` automatique en colonne *Terminé* ;
     - Panneau de création et d'édition utilisant `HybridEditor` (**WYSIWYG / Split / Markdown**) ;
     - Enregistrement des temps passés par catégorie (*dev, support, architecture, meeting, doc*).
3. **Pont Notes → Kanban** :
   - Bouton **→ Ticket Kanban** ajouté dans `/notes` pour convertir en 1 clic une note en ticket (avec lien `source_page_id`).
4. **Documentation** :
   - `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v0.4.0`), `dev_agile/backlog.md`, `dev_agile/sprint_current.md`, `docs/01_gestion_projet/historique.md`.

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Vitest** | `npm --prefix apps/web test` | **PASS** — 5/5 tests passés |
| **Build Production SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré sans erreur |

---

## 3. Scénario de Recette (Pour le Grand Testeur)

1. *(Si vous testez avec Podman)* Rebuilder le conteneur serveur pour embarquer les nouvelles routes Tickets/Kanban :
   ```sh
   podman compose -f infra/compose.yml --env-file infra/.env up -d --build server
   ```
2. Ouvrir `http://localhost:5173` → cliquer sur **Tickets & Kanban**.
3. Cliquer sur **+ Nouveau Ticket**, tester un modèle (*Bug / Incident*), rédiger en **Split / WYSIWYG / Markdown** et créer le ticket : vérifier la génération du code (`{KEY}-1`).
4. Déplacer la carte d'une colonne à l'autre par **drag & drop**, puis cliquer sur la carte pour enregistrer un temps passé (ex. `30 min`, catégorie *Développement*).
5. Aller dans **Notes (OneNote)**, ouvrir une note et cliquer sur **→ Ticket Kanban** : vérifier que le ticket apparaît bien dans le Kanban.
