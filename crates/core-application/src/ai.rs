use std::sync::Arc;

use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::ai::{AiCompletionRequest, AiProvider};
use core_domain::ports::stt::{SpeechToText, TranscriptionResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiGenerationMode {
    Ticket,
    Doc,
    Summary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiGenerateInput {
    pub mode: AiGenerationMode,
    pub raw_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiGeneratedDraft {
    pub mode: AiGenerationMode,
    pub suggested_title: String,
    pub content_md: String,
    pub provider: String,
    pub model: String,
}

/// Service applicatif combinant la dictée vocale (STT) et la génération IA (Documentation / Ticketing).
pub struct AiAssistantService {
    ai: Arc<dyn AiProvider>,
    stt: Arc<dyn SpeechToText>,
}

impl AiAssistantService {
    pub fn new(ai: Arc<dyn AiProvider>, stt: Arc<dyn SpeechToText>) -> Self {
        Self { ai, stt }
    }

    pub fn ai_provider_name(&self) -> &'static str {
        self.ai.provider_name()
    }

    pub fn stt_provider_name(&self) -> &'static str {
        self.stt.provider_name()
    }

    pub async fn transcribe(&self, audio_bytes: &[u8], language: &str) -> DomainResult<TranscriptionResult> {
        if audio_bytes.is_empty() {
            return Err(DomainError::Validation("Le flux audio est vide.".into()));
        }
        self.stt.transcribe_wav_16khz(audio_bytes, language).await
    }

    pub async fn generate_draft(&self, input: AiGenerateInput) -> DomainResult<AiGeneratedDraft> {
        let cleaned = input.raw_text.trim();
        if cleaned.is_empty() {
            return Err(DomainError::Validation(
                "Saisissez ou dictez un texte source avant de lancer la génération IA.".into(),
            ));
        }

        let system_prompt = match input.mode {
            AiGenerationMode::Ticket => {
                "Tu es un Responsable Technique senior. Transforme les notes ou la dictée en un ticket technique clair en Markdown avec les sections : ## Contexte, ## Critères d'acceptation (checklist - [ ]), ## Plan technique. Commence par un titre # concis."
            }
            AiGenerationMode::Doc => {
                "Tu es un architecte logiciel. Rédige une documentation technique ou un tutoriel clair et structuré en Markdown (# Titre, ## Prérequis, ## Étapes, ## Vérification) à partir des éléments fournis."
            }
            AiGenerationMode::Summary => {
                "Tu es un assistant de Responsable Technique. Synthétise ces notes en Markdown avec les sections : ## Synthèse, ## Décisions prises, ## Actions à mener (checklist - [ ]), ## Risques & Points bloquants."
            }
        };

        let response = self
            .ai
            .complete(&AiCompletionRequest {
                system_prompt: system_prompt.to_string(),
                user_prompt: cleaned.to_string(),
                temperature: Some(0.25),
            })
            .await?;

        let suggested_title = response
            .content
            .lines()
            .find_map(|l| l.trim().strip_prefix("# ").map(String::from))
            .unwrap_or_else(|| {
                let first: String = cleaned.chars().take(60).collect();
                first.trim().to_string()
            });

        Ok(AiGeneratedDraft {
            mode: input.mode,
            suggested_title,
            content_md: response.content,
            provider: response.provider,
            model: response.model,
        })
    }
}
