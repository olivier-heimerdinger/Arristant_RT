use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::DomainResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCompletionRequest {
    pub system_prompt: String,
    pub user_prompt: String,
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCompletionResponse {
    pub content: String,
    pub model: String,
    pub provider: String,
}

/// Port de génération IA (Ollama local, OpenAI, Anthropic).
#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn complete(&self, request: &AiCompletionRequest) -> DomainResult<AiCompletionResponse>;
    fn provider_name(&self) -> &'static str;
}
