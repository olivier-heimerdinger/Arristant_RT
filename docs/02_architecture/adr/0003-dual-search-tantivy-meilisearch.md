# ADR-0003 : Moteur de Recherche Dual — Tantivy (Desktop) et Meilisearch (Webservice)

- **Statut** : Accepté
- **Date** : 2026-12-05
- **Auteur** : Architecte IA (validé par le Responsable Technique)

## Contexte

La base documentaire, les notes et les tickets doivent être accessibles instantanément via une recherche full-text tolérante aux fautes de frappe et filtrable par facettes (`Cmd+K`), dans l'esprit de **Meilisearch**. Cependant, l'exécutable Desktop doit pouvoir fonctionner de façon autonome sans obliger l'utilisateur à lancer un conteneur Podman en permanence.

## Décision

Introduire un port `SearchEngine` dans `crates/core-domain/src/ports/search.rs` avec deux adaptateurs dans `crates/infra-search` :

1. **Adaptateur `TantivySearchAdapter` (Mode Desktop par défaut)** :
   - Bibliothèque Rust native (**Tantivy**), directement compilée dans l'exécutable Tauri.
   - Index stocké sur disque à côté de la base SQLite.
   - Recherche sub-10ms, fuzzy matching (distance de Levenshtein), facettes (type, projet, tags), surlignage d'extraits (`SnippetGenerator`).
2. **Adaptateur `MeilisearchAdapter` (Mode Webservice / Podman, et optionnel sur Desktop)** :
   - Connecteur HTTP vers l'instance **Meilisearch** déployée via Podman.
   - Tolérance aux fautes de frappe native, recherche instantanée « as-you-type », filtrage par facettes et classement de pertinence avancé.

Un service d'indexation événementiel (`IndexingService`) écoute les créations/mises à jour/suppressions de Notes, Documentations et Tickets pour maintenir l'index synchronisé de façon transparente.

## Conséquences

### Positives
- Recherche ultra-rapide dans les deux modes de déploiement.
- Possibilité de basculer de Tantivy vers Meilisearch par simple configuration.
- Reconstruire l'index depuis la base SQLite/PostgreSQL reste toujours possible via une commande `reindex`.

### Points de vigilance
- Le contrat `SearchQuery` et `SearchHit` du port `SearchEngine` doit rester agnostique du moteur pour garantir un comportement cohérent dans l'UI `Cmd+K`.
