# Rapport de Livraison — Sprint 12 : Lanceur de Programmes & Workflows PDF Bidirectionnels

- **Date** : 2026-12-07
- **Branche** : `feature/sprint-12-programs-pdf` → mergée dans `develop`
- **Périmètre `important/todo/FEATURES.md`** : Items 12 à 14 cochés `[x]` (**14/14 fonctionnalités livrées**)

---

## 1. Ce qui a été fait

1. **Ouvrir des programmes depuis Docs, Projets et Tickets** :
   - **Desktop Tauri 2** : commande native `launch_program` dans `apps/desktop/src-tauri/src/lib.rs` (exécution directe sans shell via `open` macOS / `xdg-open` Linux / `cmd /C start` Windows, avec filtrage des schémas dangereux).
   - **Frontend & Éditeur Hybride** : module `apps/web/src/lib/programs/launcher.ts` (+ tests Vitest `launcher.test.ts`), modèles rapides (`VS Code`, `SSH`, `RDP`, `Obsidian`, `Slack`, `Teams`, `Figma`, `Mail`, `Application / Fichier local`), bouton **`🚀 Programme`** dans la barre d'outils de `HybridEditor.svelte` (utilisé sur les Docs, Tickets et Fiches Projets) et rendu sûr `.rt-app-link` dans `markdown.ts`.
2. **Générer des PDF depuis Docs, Projets et Tickets** :
   - Fonctions `exportAsPdf`, `exportTicketAsPdf` (fiche ticket complète avec métadonnées, description et temps passés) et `exportProjectAsPdf` (synthèse projet + description + liste des tickets) dans `apps/web/src/lib/editor/export.ts`.
   - Boutons 1-clic **`Exporter PDF`** / **`PDF`** sur `/docs` (Docs, onglet Tickets, onglet Projets) et `/kanban` (Ticket actif + bouton **`PDF Projet`**).
3. **Générer des Docs, Projets ou Tickets depuis un PDF** :
   - Extraction texte multi-pages côté client via `pdfjs-dist` (`apps/web/src/lib/pdf/importer.ts` + tests Vitest `importer.test.ts`) avec structuration Markdown automatique et suggestion de titre / clé projet.
   - Panneau `PdfImportModal.svelte` accessible via **`📥 Importer PDF`** dans `/docs` : aperçu et édition dans `HybridEditor`, puis génération en 1 clic vers **`📄 Document`**, **`🎫 Ticket`** ou **`📦 Projet`** (automatiquement rangé dans le dossier actif).

---

## 2. Tests exécutés

- **Vitest** (`npm --prefix apps/web test`) : **20/20 tests passés** (dont `launcher.test.ts` et `importer.test.ts`).
- **Build production SvelteKit** (`npm --prefix apps/web run build`) : **OK** sans erreur.

---

## 3. Scénario de Recette (Grand Testeur)

1. **Ouvrir un programme** :
   - Dans un **Doc** (`/docs`), un **Ticket** (`/kanban`) ou une **Fiche Projet** (`/docs` → onglet `📦 Projets`), cliquez sur **`🚀 Programme`**, choisissez par ex. `VS Code` ou `SSH Terminal`, saisissez votre cible (ex. `vscode://file/Users/olhei/Dev/NoteRust` ou `ssh://user@serveur`) puis cliquez sur **Insérer**.
   - Cliquez sur le lien `🚀 ...` dans l'aperçu : le programme s'ouvre !
2. **Exporter en PDF** :
   - Cliquez sur **`Exporter PDF`** sur un Document, **`PDF`** sur un Ticket ou un Projet dans `/docs`, ou **`PDF Projet`** / **`Exporter PDF`** sur `/kanban` → la vue imprimable/PDF s'ouvre avec la mise en page complète.
3. **Importer un PDF → Doc / Ticket / Projet** :
   - Dans `/docs`, cliquez sur **`📥 Importer PDF`**, sélectionnez n'importe quel fichier `.pdf`.
   - Vérifiez le texte extrait dans l'éditeur, ajustez le titre/clé si besoin, puis cliquez sur **`📄 Générer un Document`**, **`🎫 Générer un Ticket`** ou **`📦 Générer un Projet`**.
