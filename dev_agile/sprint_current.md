# Sprint Actif — Sprint 5 (Planification MS Project / Gantt) → Préparation Sprint 6

## Objectif du Sprint 5 (Terminé — Prêt pour recette)
Offrir une vue de planification projet type MS Project / Gantt alimentée directement par les tickets du Kanban, avec gestion des jalons, dépendances (FS/SS/FF/SF), blocage des cycles, calcul du chemin critique (CPM) et alertes de conflits de dates.

### DONE (Sprint 5)
- [x] **P5-01** : `GanttService` (`crates/core-application/src/gantt.rs`), persistance `task_dependencies` SQLite & PostgreSQL, endpoints Axum & IPC Tauri 2.
- [x] **P5-02** : Vue `/gantt` avec frise chronologique (2 sem / 1 mois / Trimestre), édition dates & `%`, création de jalons, chemin critique, alertes conflits et gestion des dépendances.
- [x] **P5-03** : Tests unitaires CPM (`cpm.test.ts`), documentation (`api_contract.md`, `guide_utilisateur.md` `v0.6.0`, `important/done/20261206_Sprint5_Planification_Gantt.md`) et push GitHub.

---

## Prochain Sprint — Sprint 6 : Dictée Vocale Auto-hébergée & Assistant IA
- [ ] **P6-01** : Enregistrement micro navigateur/WebView + port `SpeechToText` (**Whisper / Speaches** + concurrent auto-hébergé **Vosk / Sherpa-ONNX**).
- [ ] **P6-02** : Port `AiProvider` (**Ollama** local + **OpenAI / Anthropic**) et paramétrage dans `/settings`.
- [ ] **P6-03** : Workflows IA assistés avec prévisualisation : *Dictée/Note → Ticket structuré* et *Notes → Documentation/Tutoriel*.
