# Guide Utilisateur — Assistant R.T.

> **Version du document** : `1.5.0` (Gestion horaire, Temps passé, RAF & Timeline Gantt exacte)  
> Manuel de référence complet pour utiliser **Assistant R.T.** au quotidien (mode Desktop Tauri 2 & mode Webservice Docker/Podman).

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

### 3.1. Prise de Notes (type OneNote) & Éditeur WYSIWYG / Markdown *(Disponible — Sprint 2)*
Cliquez sur **Notes (OneNote)** dans la barre latérale gauche :
1. **Hiérarchie à 3 colonnes** :
   - **Carnets** : créez autant de carnets que nécessaire (ex. *Pilotage Technique*, *Architecture*, *Équipe*).
   - **Sections colorées** : attribuez une couleur à chaque section pour un repérage immédiat.
   - **Pages & Sous-pages** : créez des pages principales (`+ Page`), des sous-pages imbriquées (`+ Sous-page`), épinglez vos notes clés (`📌`) ou archivez-les.
2. **Éditeur Hybride (3 modes)** :
   - **WYSIWYG** : édition directe enrichie.
   - **Split** *(mode par défaut)* : Markdown à gauche, aperçu enrichi en temps réel à droite.
   - **Markdown** : édition plein écran en Markdown canonique.
   - Barre d'outils rapide : `H1`, `H2`, **Gras**, *Italique*, `Code`, Bloc de code, Liste, Checklist `☑ Tâche`, Citation, **`🔗 URL`**, **`🖼️ Image / SVG`**, **`SVG`**.
   - **URLs** : utilisez le bouton `🔗 URL` ou collez directement une adresse `https://...` (elle devient automatiquement cliquable).
   - **Images (Copier-coller ou Fichier)** : faites simplement **`⌘V` / `Ctrl+V`** d'une capture d'écran dans l'éditeur ou cliquez sur **`🖼️ Image / SVG`** pour choisir un ou plusieurs fichiers (`PNG, JPG, WebP, GIF, SVG`). Les images sont enregistrées côté serveur (`/api/v1/attachments`) ou intégrées localement hors-ligne.
   - **Intégration SVG** : importez un fichier `.svg` ou cliquez sur **`SVG`** pour insérer un bloc ```` ```svg ```` rendu et sanitisé en direct.
   - **Exports 1-clic (`MD` / `HTML` / `PDF`)** : utilisez les boutons **`MD`**, **`HTML`** (page HTML5 autonome avec styles, images et SVG) et **`PDF`** (mise en page d'impression dédiée) directement dans la barre d'outils de l'éditeur.
3. **Sauvegarde automatique & Révisions** :
   - Toute saisie est enregistrée automatiquement après une courte pause (indicateur `Sauvegardé à HH:MM`).
   - Cliquez sur **Révision** pour créer un point de restauration, puis ouvrez **Historique (N)** pour consulter et restaurer une version antérieure en 1 clic.
   - Si le backend Rust n'est pas démarré, l'interface bascule automatiquement en **Mode Local** (persistance navigateur) pour vous permettre de tester sans friction.

### 3.2. Ticketing Rapide & Vue Kanban *(Disponible — Sprint 3)*
Cliquez sur **Tickets & Kanban** dans la barre latérale gauche :
1. **Tableau Kanban multi-projets** : sélectionnez un projet en haut à droite. Ses 5 colonnes standards (*Backlog, À faire, En cours, Revue, Terminé*) sont créées automatiquement, et vous pouvez ajouter des colonnes personnalisées.
2. **Création rapide & Modèles** : cliquez sur **+ Nouveau Ticket**, choisissez éventuellement un modèle (*Bug / Incident*, *Fonctionnalité*, *Support Technique*, *Dette Technique*) et rédigez le ticket avec l'éditeur hybride **WYSIWYG / Split / Markdown**. Le code ticket (`INFRA-1`, `INFRA-2`…) est généré automatiquement.
3. **Glisser-déposer & Limites WIP** : déplacez une carte d'une colonne à l'autre par drag & drop ; si une colonne dépasse sa limite WIP, son compteur passe en rouge. Déposer un ticket dans *Terminé* passe automatiquement son avancement à `100%`.
4. **Détail, Planification Horaire, Temps passés & RAF** *(enrichi Sprint 13)* : cliquez sur une carte pour définir ses dates/heures (**Début / Fin**), son **Temps estimé** (`4h`, `2h30`, `45m`), consulter son **Temps passé cumulé**, ajuster son **RAF (Reste À Faire)** (calculé automatiquement `Estimé - Passé` par défaut, avec alerte de dépassement en cas de dérive) et enregistrer vos temps de **Développement**, **Support**, **Architecture**, **Réunion** ou **Documentation**. Les cartes Kanban affichent directement le récapitulatif `Est. · Passé · RAF`.
5. **Conversion Note → Ticket en 1 clic** : depuis **Notes (OneNote)**, cliquez sur **→ Ticket Kanban** pour transformer instantanément la note affichée en ticket lié à la page d'origine.

### 3.3. Base Documentaire & Recherche Globale (`Cmd+K`) *(Disponible — Sprint 4)*
1. **Recherche globale instantanée (`⌘K` sur macOS / `Ctrl+K` sur Windows/Linux)** :
   - Ouvrez la palette depuis n'importe quel écran (ou via le bouton **Rechercher… ⌘K** dans la barre latérale).
   - Filtrez par facette (**Tous**, **Notes**, **Documentation**, **Tickets**) et cliquez sur un résultat pour y accéder directement.
   - En mode **Podman**, la recherche est propulsée par **Meilisearch** (tolérance aux fautes de frappe et indexation temps réel). En mode **Desktop**, elle utilise le moteur Rust embarqué.
2. **Espace Documentation & Dossiers Hiérarchiques (`/docs`)** *(enrichi Sprint 10)* :
   - **Dossiers & Sous-dossiers** : créez des dossiers à la racine ou en sous-dossier du dossier actif (`Créer dans « ... »`). Cliquez sur **`⚙`** à côté d'un dossier pour le **Renommer**, le **Déplacer** dans un autre dossier ou à la racine (les boucles circulaires sont automatiquement bloquées), ou le **Supprimer** (les sous-dossiers et documents contenus sont replacés à la racine sans perte).
   - **Gestion complète des Documents** : créez un document directement dans le dossier sélectionné, **Renommez-le** depuis le champ titre, **Déplacez-le** vers n'importe quel dossier (ou autre domaine/section) via les menus déroulants dédiés, ou **Supprimez-le** avec confirmation en 2 clics.
   - **Fichiers, Tickets & Projets dans les Dossiers** *(Sprint 11)* : utilisez les onglets **`📎 Fichiers`**, **`🎫 Tickets`** et **`📦 Projets`** en haut de `/docs` pour téléverser tout type de fichier dans un dossier, classer vos tickets et projets dans l'arborescence, et ouvrir la fiche d'un projet pour y rédiger sa description enrichie.
   - **Pointeurs croisés (`📌 Pointer`)** *(Sprint 11)* : dans n'importe quel **Doc**, **Ticket** ou **Fiche Projet**, cliquez sur **`📌 Pointer`** dans la barre d'outils de l'éditeur hybride (ou sur `📌 Dans doc` / `Copier lien` depuis les listes) pour insérer un lien cliquable direct vers un **Fichier**, un **Doc**, un **Ticket** ou un **Projet**.
   - **Ouvrir des programmes (`🚀 Programme`)** *(Sprint 12)* : cliquez sur **`🚀 Programme`** dans l'éditeur (Docs, Projets ou Tickets) pour insérer un lanceur rapide (`VS Code`, `SSH`, `RDP`, `Obsidian`, `Slack`, `Teams`, `Figma`, `Mail`, ou application locale `file:///`). En mode Desktop Tauri 2, le programme s'ouvre nativement via l'OS ; en mode Web, le protocole système est déclenché.
   - **Export PDF (Docs, Projets & Tickets) & Import PDF (`📥 Importer PDF`)** *(Sprint 12)* : exportez en PDF n'importe quel Document, Ticket (fiche complète + temps passés) ou Projet (synthèse + liste des tickets) depuis `/docs` ou `/kanban`. Cliquez sur **`📥 Importer PDF`** dans `/docs` pour extraire automatiquement le texte d'un fichier `.pdf` en Markdown éditable et générer un **Document**, un **Ticket** ou un **Projet** en 1 clic.
   - Consultez le **Sommaire automatique** généré en temps réel depuis vos titres `#`, `##`, `###`, exportez en **`.md` / `.html` / `.pdf`**, ou déclenchez une **Réindexation Meilisearch**.

### 3.4. Planification Projet — Vue MS Project / Gantt *(Disponible — Sprint 5)*
Cliquez sur **Planification (Gantt)** dans la barre latérale gauche :
1. **Synchronisation directe avec les Tickets & Gestion Horaire** *(enrichi Sprint 13)* : toutes les tâches affichées dans le Gantt proviennent directement de vos tickets Kanban. Saisissez les **dates et heures** (`Début / Fin`), le **Temps estimé**, le **Temps passé** (bouton **`+`** en ligne) et le **RAF (Reste À Faire)** avec **ligne Total Projet** en pied de tableau et détection automatique des dépassements de charge.
2. **Échelles temporelles & Timeline exacte** : basculez entre **`Jour (h)`** (vue horaire 24h), **`Semaine`**, **`2 sem.`**, **`1 mois`** et **`Trimestre`**, avec navigation `◀ / Auto / ▶`, quadrillage vertical aligné, repère **Maintenant** et mention explicite *Non planifiée* pour les tâches sans dates.
3. **Jalons (Milestones)** : utilisez la barre **◆ Ajouter un jalon** pour poser une date clé (affichée en losange doré sur la frise).
4. **Dépendances & Chemin Critique** : liez deux tâches en bas de page (**FS** Fin→Début, **SS** Début→Début, **FF** Fin→Fin, **SF** Début→Fin). Le moteur détecte automatiquement les **boucles circulaires** (bloquées), met en évidence le **chemin critique** en rouge et affiche un bandeau d'alerte en cas de **conflit de dates**.

### 3.5. Dictée Vocale & Assistant IA *(Disponible — Sprint 6)*
Cliquez sur **Dictée & Assistant IA** (`/ai`) dans la barre latérale gauche :
1. **Capture Vocale** :
   - **🎙️ Dicter (Navigateur fr-FR)** : transcription instantanée directement dans la zone de saisie via le micro.
   - **🔴 Audio → Whisper / Vosk** : enregistre votre voix et l'envoie vers votre conteneur auto-hébergé **Whisper (Speaches)** (`--profile stt`) ou le concurrent léger **Vosk** (`--profile stt-alt`).
2. **Génération IA (Ollama local / OpenAI / Anthropic)** :
   - Cliquez sur **Générer un Ticket structuré**, **Rédiger une Documentation / Tuto** ou **Résumer & Extraire les Actions**.
   - Si aucun serveur IA n'est encore démarré, un brouillon structuré local est proposé automatiquement afin que vous puissiez quand même travailler.
3. **Validation Humaine & Publication 1-clic** :
   - Relisez et ajustez le brouillon dans l'éditeur hybride **WYSIWYG / Split / Markdown**.
   - Publiez directement vers **→ Créer Ticket Kanban**, **→ Publier dans Documentation** ou **→ Enregistrer en Note**.

### 3.6. Tableau de Bord, Rapports R.T. & Confort d'Écran *(Disponible — v1.0.0)*
1. **Tableau de bord consolidé (`/`)** :
   - Vue synthétique immédiate : **Projets actifs**, **Tickets ouverts**, **Priorité Haute/Critique**, **Tâches en retard** et **Jalons à venir**.
   - **Rapports automatiques des temps** (*Développement, Support, Architecture, Réunions, Documentation*) exportables en **Markdown (`.md`)** et **CSV (`.csv`)**.
2. **Archives Kanban & Ajout rapide Gantt** :
   - Dans **Tickets & Kanban**, cliquez sur **Archives (N)** pour consulter vos tickets archivés et les **Restaurer** en 1 clic.
   - Dans **Planification (Gantt)**, utilisez la barre **+ Tâche** pour créer une tâche directement avec ses dates début/fin.
3. **Colonnes rétractables (Mode Plein Écran)** :
   - Cliquez sur **`◀`** dans le menu latéral gauche (rouvrable via **`☰ Menu`**) pour masquer le menu principal (préférence mémorisée).
   - Dans **Notes**, utilisez **`◀ Plein écran` / `▶ Carnets`** pour masquer les 2 colonnes de gauche ; dans **Documentation**, utilisez **`◀ Domaines`** et **`Sommaire ▶`**.

### 3.7. Espaces Invités & Multi-Utilisateur (Authelia) *(Disponible — Sprint 9)*
- **Connexion d'un invité via Authelia** : dès qu'un nouvel utilisateur se connecte avec son compte Authelia, son propre espace isolé (**👤 Espace de \<Nom\>**) est créé automatiquement — ses Projets, Notes, Documentations, Tickets Kanban et plannings Gantt sont totalement séparés des vôtres.
- **Créer un espace invité ou changer d'espace** : utilisez le sélecteur **Espace actif** en bas de la barre latérale gauche et le bouton **`+ Invité`** pour créer un nouvel espace cloisonné en 1 clic.

---

## 4. Comment Piloter & Tester le Projet (Workflow `important/`)

En tant que **Grand Testeur**, vous pilotez le développement directement depuis le dossier `important/` :

1. **Déposer une demande / tâche / bug** : créez un fichier Markdown dans `important/todo/` (ex. `20261206_ajout_filtre_kanban.md`).
2. **Poser une question technique ou fonctionnelle** : créez un fichier Markdown dans `important/questions/` (ex. `20261206_synchro_sqlite_postgres.md`).
3. **Consulter ce qui a été réalisé et comment le tester** : ouvrez le rapport correspondant dans `important/done/` — chaque livraison y documente **ce qui a été fait**, **comment c'est fait**, **les tests exécutés** et **le scénario de recette étape par étape**.
