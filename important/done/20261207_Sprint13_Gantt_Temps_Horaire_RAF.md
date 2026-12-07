# Rapport de Livraison — Sprint 13 : Gestion Horaire, Temps Passé, RAF & Correctif Timeline Gantt

- **Date** : 2026-12-07
- **Branche** : `feature/sprint-13-gantt-time-raf` → mergée dans `develop` et `main` (tag `v1.2.1`)

---

## 1. Cause du bug Timeline Gantt & Corrections apportées

- **Cause identifiée** :
  1. Lorsqu'une tâche n'avait pas de dates (`start_date = null`, `due_date = null`), `barGeometry` utilisait `created_at` et `+3 jours` par défaut, affichant une fausse barre bleue identique à une tâche planifiée.
  2. La fenêtre mélangeait heure locale (`windowStart`) et UTC (`T09:00:00Z`), sans quadrillage vertical aligné sur les graduations.
- **Corrections** :
  - Nouveau calcul pur `computeGanttBarGeometry` (`apps/web/src/lib/tickets/time.ts`, testé par Vitest) :
    - Une tâche sans `start_date` ni `due_date` affiche explicitement **`Non planifiée — saisir Début / Fin`** au lieu d'une fausse barre.
    - Les barres planifiées sont positionnées à la minute près sur `[windowStartMs, windowEndMs]`, avec quadrillage vertical aligné sur chaque graduation et marqueur rouge **Maintenant**.
    - Navigation de fenêtre `◀ / Auto / ▶` + **5 échelles** : **`Jour (h)`** (vue horaire 00h→24h), **`Semaine`**, **`2 sem.`**, **`1 mois`**, **`Trimestre`**.

---

## 2. Gestion du Temps Horaire, Temps Passé & RAF (Gantt & Kanban)

- **Migration SQLite & PostgreSQL** (`202612070004_ticket_raf.sql`) : ajout rétro-compatible de `remaining_minutes INTEGER` sur `tickets`.
- **Saisie humaine des durées** : `4h`, `2h30`, `1.5`, `45m`, `0`.
- **Calcul du RAF (Reste À Faire)** :
  - Automatique par défaut : `RAF = max(0, Estimé - Passé)`.
  - Surcharge manuelle possible sur chaque ticket (Gantt ou Kanban) ; vider le champ ou cliquer sur `(Auto)` revient au calcul automatique.
  - Alerte visuelle **dérive / dépassement** en rouge si `Passé + RAF > Estimé`.
- **Sur `/gantt`** : colonnes `Début (date/h)`, `Fin (date/h)`, `Estimé`, `Passé` (avec bouton `+` de saisie rapide en ligne), `RAF`, `%`, et **Ligne Total Projet** en pied de tableau.
- **Sur `/kanban`** : affichage `Est. · Passé · RAF` directement sur chaque carte, bloc **Planification horaire & Suivi de charge** dans la fiche détail du ticket, et saisie temps passé au format `1h30` / `45m`.

---

## 3. Tests exécutés

- **Vitest** (`npm --prefix apps/web test`) : **23/23 tests passés** (dont 3 nouveaux tests dans `apps/web/src/lib/tickets/time.test.ts`).
- **Build production SvelteKit** (`npm --prefix apps/web run build`) : **OK** sans erreur.
