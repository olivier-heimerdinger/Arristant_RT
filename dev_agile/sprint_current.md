# Sprint Actif — Sprint 11 Terminé (Fichiers, Classement Unifié & Pointeurs Croisés)

## Bilan Global (Phases 0 à 11 Terminées)
- [x] **Phases 0 à 9** : Architecture Hexagonale Duale, Notes OneNote, Éditeur Hybride, Kanban + Archives, Documentation + Cmd+K, Gantt + CPM, Dictée & IA, Dashboard R.T., Traefik TLS + Authelia `ForwardAuth`, Espaces Invités multi-utilisateur.
- [x] **Sprint 10** : Dossiers hiérarchiques (CRUD + anti-cycle) & gestion complète des Docs (renommer, déplacer, supprimer).
- [x] **Sprint 11** : Gestionnaire de **Fichiers** dans les dossiers (`POST/GET/PATCH/DELETE /api/v1/files`), classement unifié des **Docs, Fichiers, Tickets et Projets** dans les dossiers, et **Pointeurs croisés** (`📌 Pointer`) dans `HybridEditor` avec liens internes profonds (`/docs?doc=`, `/kanban?project=&ticket=`, `/api/v1/attachments/`).

## Prochaine étape (Sprint 12)
- **Sprint 12** (items 12 à 14 de `important/todo/FEATURES.md`) :
  - Ouverture de programmes depuis Docs, Projets et Tickets (URI schemes en Web + exécution native Tauri 2).
  - Export PDF complet depuis Docs, Projets et Tickets.
  - Import PDF → extraction texte & génération assistée de Doc, Projet ou Ticket.
