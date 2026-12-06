# Sprint Actif — Sprint 6 (Dictée Vocale & Assistant IA) → Préparation Sprint 7 (Release v1.0)

## Objectif du Sprint 6 (Terminé — Prêt pour recette)
Intégrer la dictée vocale auto-hébergée (Whisper / Vosk + dictée live navigateur) et l'assistant IA multi-fournisseurs (Ollama local / OpenAI / Anthropic) avec prévisualisation humaine et publication directe vers Kanban, Documentation et Notes.

### DONE (Sprint 6)
- [x] **P6-01** : `WhisperSttAdapter`, `SherpaVoskSttAdapter` (`crates/infra-stt`) + capture micro `MediaRecorder` et Web Speech API `fr-FR`.
- [x] **P6-02** : `OllamaAiAdapter`, `OpenAiAdapter`, `AnthropicAdapter` (`crates/infra-ai`) + `AiAssistantService` (`crates/core-application/src/ai.rs`).
- [x] **P6-03** : Atelier `/ai`, tests Vitest (`drafts.test.ts`), documentation (`api_contract.md`, `guide_utilisateur.md` `v0.7.0`, `important/done/20261206_Sprint6_Dictee_Assistant_IA.md`) et push GitHub.

---

## Prochain Sprint — Sprint 7 : Tableau de Bord R.T., Rapports de Temps & Release v1.0 (+ Retours Recette)
- [ ] **P7-01** : Dashboard R.T. consolidé (KPIs projets, tickets critiques, jalons proches, tâches en retard).
- [ ] **P7-02** : Rapports automatiques des temps (Dev / Support / Architecture / Réunion / Doc) exportables en Markdown et CSV.
- [ ] **REC-01 / REC-03** : Intégration des retours recette Grand Testeur (visibilité/restauration des tickets archivés + ajout direct d'une tâche depuis le Gantt).
- [ ] **P7-03** : Audit qualité final, mise à jour `docs/guide_utilisateur.md` (`v1.0.0`) et préparation Release `v1.0.0`.
