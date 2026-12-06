//! Adaptateurs IA multi-fournisseurs (ADR-0004).
//!
//! Supporte Ollama (local / Privacy First), OpenAI et Anthropic.
//! L'implémentation complète des prompts métier sera livrée au Sprint 6.

use async_trait::async_trait;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::ai::{AiCompletionRequest, AiCompletionResponse, AiProvider};

pub struct OllamaAiAdapter {
    pub base_url: String,
    pub model: String,
}

#[async_trait]
impl AiProvider for OllamaAiAdapter {
    async fn complete(&self, _request: &AiCompletionRequest) -> DomainResult<AiCompletionResponse> {
        Err(DomainError::NotConfigured(
            "Le connecteur Ollama sera activé au Sprint 6.".into(),
        ))
    }

    fn provider_name(&self) -> &'static str {
        "ollama (local)"
    }
}
