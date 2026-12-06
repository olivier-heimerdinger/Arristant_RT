# ADR-0006 : Cloisonnement Multi-Utilisateur & Espaces Invités Isolés (`Workspaces`)

- **Statut** : Accepté
- **Date** : 2026-12-06
- **Auteur** : Architecte IA (validé par le Responsable Technique)

## Contexte

Derrière **Traefik + Authelia**, plusieurs personnes peuvent accéder à l'instance auto-hébergée d'Assistant R.T. Un invité (collaborateur, chef de projet, client interne ou ami testeur) doit pouvoir disposer de **son propre espace Assistant R.T. complètement isolé** sans jamais voir ni altérer les projets, notes, documentations, tickets ou plannings du Responsable Technique.

## Décision

1. **Table `workspaces` + clé `workspace_id` sur les racines de données (`projects`, `notebooks`)** :
   - Migrations `202612060002_workspaces.sql` (SQLite et PostgreSQL).
   - Un espace principal par défaut (`00000000-0000-7000-8000-000000000001`) hérite de toutes les données existantes (100 % rétro-compatible).
   - Les `sections`, `pages`, `kanban_columns`, `tickets`, `task_dependencies` et `time_entries` héritent naturellement du cloisonnement via leur `project_id` ou `notebook_id`.
2. **Provisioning automatique au premier login Authelia** :
   - Lorsqu'un nouvel utilisateur (`Remote-User`) accède à `/api/v1/workspaces` et n'est pas membre des groupes admin (`admins`, `admin`, `rt`), un espace personnel `Espace de <Nom>` (`is_guest = true`, `owner_username = <Remote-User>`) est créé automatiquement.
   - Un utilisateur invité ne voit **que** ses propres espaces (`WHERE owner_username = $1`).
   - L'administrateur R.T. voit son espace principal et peut également créer/basculer vers des espaces invités dédiés (`+ Invité`).
3. **Sélection d'espace vérifiée côté serveur (`X-Workspace-Id`)** :
   - Le frontend transmet `X-Workspace-Id` sur chaque requête HTTP.
   - `WorkspaceService::resolve_active_workspace()` vérifie systématiquement que l'espace demandé appartient à la liste autorisée de l'utilisateur courant ; toute tentative d'accès croisé est rejetée.

## Conséquences

- Accueil d'invités sans friction (zéro création manuelle en base de données : il suffit que la personne ait un compte Authelia).
- Isolation logique propre au niveau SQLite et PostgreSQL.
