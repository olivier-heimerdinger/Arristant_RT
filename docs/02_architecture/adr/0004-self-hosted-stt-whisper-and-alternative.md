# ADR-0004 : Dictée Vocale Auto-hébergée (Whisper + Concurrent) et Connecteur IA

- **Statut** : Accepté
- **Date** : 2026-12-05
- **Auteur** : Architecte IA (validé par le Responsable Technique)

## Contexte

Le Responsable Technique souhaite pouvoir dicter rapidement des notes, des comptes-rendus ou des tickets, puis exploiter l'IA pour structurer ces éléments en tickets ou en documentation technique. La confidentialité des données techniques d'entreprise impose une approche **Privacy First** (auto-hébergeable), avec le choix entre **Whisper** et un **moteur concurrent auto-hébergé**.

## Décision

### 1. Port `SpeechToText` (`crates/infra-stt`)
Définir une interface commune `SpeechToText::transcribe(audio_pcm_16khz, lang)` avec deux familles d'adaptateurs auto-hébergés :

- **Adaptateur principal — Whisper** :
  - **Mode Desktop** : `whisper-rs` (bindings Rust de `whisper.cpp`, accélération Metal sur macOS Apple Silicon / CPU AVX).
  - **Mode Webservice (Podman)** : Conteneur `faster-whisper-server` (ou `speaches`) exposant une API compatible `/v1/audio/transcriptions`.
- **Adaptateur concurrent auto-hébergé — Sherpa-ONNX / Vosk** :
  - **Sherpa-ONNX** (modèles Zipformer / Parakeet / SenseVoice en ONNX) ou **Vosk** : moteurs open-source légers, très rapides sur CPU sans GPU, capables de faire du streaming temps réel mot-à-mot en français.
  - Sélectionnable dans les paramètres de l'application sans modifier l'interface de dictée.

### 2. Port `AiProvider` (`crates/infra-ai`)
Définir une interface commune `AiProvider::complete(prompt, context, schema)` supportant :
- **Ollama** (local ou conteneur Podman) — mode par défaut « Privacy First » ;
- **OpenAI API** et **Anthropic API** — activables par clé API (stockée dans `.env` ou trousseau système, jamais dans Git).

Toutes les générations IA (création de ticket, rédaction de tutoriel/doc, résumé) passent par une **étape de prévisualisation et validation humaine** avant enregistrement.

## Conséquences

### Positives
- Fonctionnement 100 % hors-ligne possible (Whisper ou Sherpa-ONNX/Vosk + Ollama).
- Résilience et flexibilité : si un modèle est trop lourd sur une machine donnée, l'utilisateur bascule en 1 clic sur le moteur concurrent plus léger.

### Points de vigilance
- Prévoir un gestionnaire de téléchargement de modèles dans les paramètres (afin de ne pas alourdir le binaire initial avec des poids de plusieurs centaines de Mo).
- Harmoniser le format audio capturé depuis le navigateur/WebView (WAV PCM 16 kHz mono).
