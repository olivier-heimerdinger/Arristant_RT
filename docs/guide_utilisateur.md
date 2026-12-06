# Guide Utilisateur — Assistant R.T.

> **Version du document** : `0.2.0` (Sprint 1 — Socle Technique Dual & Gestion des Projets)  
> Ce guide est mis à jour **à chaque nouvelle fonctionnalité livrée**. Il constitue le manuel de référence pour utiliser **Assistant R.T.** au quotidien.

---

## 1. Présentation Générale

**Assistant R.T.** est votre poste de pilotage de Responsable Technique. Il centralise au même endroit :
1. Vos **notes structurées** (organisation type Microsoft OneNote : Carnets → Sections → Pages) ;
2. Votre **éditeur hybride** (bascule instantanée **WYSIWYG ↔ Markdown**) ;
3. Vos **tickets** et votre **tableau Kanban** ;
4. Votre **planification projet** (vue **MS Project / Gantt** avec jalons et dépendances) ;
5. Votre **base documentaire** avec recherche ultra-rapide (`Cmd+K`) ;
6. La **dictée vocale auto-hébergée** (Whisper ou moteur concurrent léger) et l'**assistant IA** (génération de tickets et de documentation).

---

## 2. Deux Modes d'Utilisation

Assistant R.T. fonctionne exactement de la même manière dans deux environnements complémentaires :

| Mode | Quand l'utiliser ? | Stockage & Recherche |
| :--- | :--- | :--- |
| **Exécutable Desktop (Tauri 2)** | Usage quotidien sur votre poste, même sans connexion internet. | **SQLite** local + moteur **Tantivy** intégré |
| **Webservice Auto-hébergé (Podman)** | Accès depuis un navigateur quand vous n'avez pas votre machine principale. | **PostgreSQL** + **Meilisearch** + **RustFS** |

*(Les procédures d'installation et de lancement sont détaillées dans [docs/04_deploiement/podman_setup.md](./04_deploiement/podman_setup.md).)*

### Premiers pas (Sprint 1)
1. **Tableau de bord R.T.** : Vérifiez en un coup d'œil l'état des moteurs actifs (**Runtime**, **Base de données**, **Recherche**, **Stockage**, **Dictée STT**, **Assistant IA**).
2. **Créer un Projet Technique** : Saisissez une **clé courte** (2 à 10 caractères alphanumériques, ex. `INFRA`, `ERP`), un **nom** et une description optionnelle, puis cliquez sur **Ajouter**. Vous pouvez archiver un projet à tout moment via **Archiver**.
3. **Changer le thème (Clair / Sombre / Système)** : Ouvrez **Paramètres & Moteurs** dans la barre latérale gauche et choisissez votre mode d'affichage (par défaut, le logiciel suit automatiquement votre OS).

---

## 3. Modules Fonctionnels (Feuille de Route du Manuel)

Chaque section ci-dessous sera enrichie avec les captures, raccourcis clavier et pas-à-pas au fur et à mesure des Sprints :

### 3.1. Prise de Notes (type OneNote) & Éditeur WYSIWYG / Markdown *(Sprint 2)*
- Création et organisation de **Carnets**, **Sections** (codes couleur) et **Pages / Sous-pages**.
- Bascule instantanée **WYSIWYG ↔ Markdown brut** dans l'éditeur.
- Insertion de pièces jointes, blocs de code, checklists et liens internes.

### 3.2. Ticketing Rapide & Vue Kanban *(Sprint 3)*
- Création express d'un ticket à partir d'un raccourci clavier ou d'un modèle (*Bug, Feature, Support, Dette Technique*).
- Déplacement des cartes sur le tableau **Kanban**, filtres multi-critères et limites WIP.
- Conversion d'une note en ticket en 1 clic.

### 3.3. Base Documentaire & Recherche Globale (`Cmd+K`) *(Sprint 4)*
- Organisation de la documentation technique par projet/domaine.
- Recherche instantanée tolérante aux fautes de frappe sur les notes, la documentation et les tickets (Tantivy en Desktop / Meilisearch en Webservice).

### 3.4. Planification Projet — Vue MS Project / Gantt *(Sprint 5)*
- Lecture et édition directe des tâches sur la frise chronologique (jour / semaine / mois).
- Création de **jalons**, liaison de **dépendances** (FS/SS/FF) et lecture du **chemin critique**.

### 3.5. Dictée Vocale & Assistant IA *(Sprint 6)*
- Choix du moteur de dictée auto-hébergé (**Whisper** ou **Sherpa-ONNX / Vosk**).
- Paramétrage du fournisseur IA (**Ollama** local par défaut, ou **OpenAI / Anthropic**).
- Génération assistée de tickets et de documentation avec **validation préalable** (aperçu avant insertion).

### 3.6. Tableau de Bord & Rapports R.T. *(Sprint 7)*
- Suivi quotidien des priorités, jalons et retards.
- Export des rapports de temps de développement et de support.

---

## 4. Comment Piloter & Tester le Projet (Workflow `important/`)

En tant que **Grand Testeur**, vous pilotez le développement directement depuis le dossier `important/` :

1. **Déposer une demande / tâche / bug** : créez un fichier Markdown dans `important/todo/` (ex. `20261206_ajout_filtre_kanban.md`).
2. **Poser une question technique ou fonctionnelle** : créez un fichier Markdown dans `important/questions/` (ex. `20261206_synchro_sqlite_postgres.md`).
3. **Consulter ce qui a été réalisé et comment le tester** : ouvrez le rapport correspondant dans `important/done/` — chaque livraison y documente **ce qui a été fait**, **comment c'est fait**, **les tests exécutés** et **le scénario de recette étape par étape**.
