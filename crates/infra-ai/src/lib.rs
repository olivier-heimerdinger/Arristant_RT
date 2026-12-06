//! Adaptateurs IA multi-fournisseurs (ADR-0004).
//!
//! - `OllamaAiAdapter` : modèle local / Podman (Privacy First).
//! - `OpenAiAdapter` : API OpenAI (`/v1/chat/completions`).
//! - `AnthropicAdapter` : API Anthropic (`/v1/messages`).

use async_trait::async_trait;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::ai::{AiCompletionRequest, AiCompletionResponse, AiProvider};
use serde::Deserialize;
use serde_json::json;

pub struct OllamaAiAdapter {
    base_url: String,
    model: String,
    http: reqwest::Client,
}

impl OllamaAiAdapter {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            model: model.into(),
            http: reqwest::Client::new(),
        }
    }
}

#[derive(Deserialize)]
struct OllamaChatResp {
    message: Option<OllamaMsg>,
}

#[derive(Deserialize)]
struct OllamaMsg {
    content: String,
}

#[async_trait]
impl AiProvider for OllamaAiAdapter {
    async fn complete(&self, request: &AiCompletionRequest) -> DomainResult<AiCompletionResponse> {
        let url = format!("{}/api/chat", self.base_url);
        let res = self
            .http
            .post(url)
            .json(&json!({
                "model": self.model,
                "stream": false,
                "options": { "temperature": request.temperature.unwrap_or(0.3) },
                "messages": [
                    { "role": "system", "content": request.system_prompt },
                    { "role": "user", "content": request.user_prompt }
                ]
            }))
            .send()
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "ollama".into(),
                message: e.to_string(),
            })?;

        if !res.status().is_success() {
            return Err(DomainError::Infrastructure {
                provider: "ollama".into(),
                message: format!("HTTP {} depuis Ollama", res.status()),
            });
        }

        let parsed: OllamaChatResp = res.json().await.map_err(|e| DomainError::Infrastructure {
            provider: "ollama".into(),
            message: e.to_string(),
        })?;

        Ok(AiCompletionResponse {
            content: parsed.message.map(|m| m.content).unwrap_or_default(),
            model: self.model.clone(),
            provider: "ollama (local)".into(),
        })
    }

    fn provider_name(&self) -> &'static str {
        "ollama (local)"
    }
}

pub struct OpenAiAdapter {
    api_key: String,
    model: String,
    http: reqwest::Client,
}

impl OpenAiAdapter {
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
            http: reqwest::Client::new(),
        }
    }
}

#[derive(Deserialize)]
struct OpenAiResp {
    choices: Vec<OpenAiChoice>,
}

#[derive(Deserialize)]
struct OpenAiChoice {
    message: OllamaMsg,
}

#[async_trait]
impl AiProvider for OpenAiAdapter {
    async fn complete(&self, request: &AiCompletionRequest) -> DomainResult<AiCompletionResponse> {
        let res = self
            .http
            .post("https://api.openai.com/v1/chat/completions")
            .bearer_auth(&self.api_key)
            .json(&json!({
                "model": self.model,
                "temperature": request.temperature.unwrap_or(0.3),
                "messages": [
                    { "role": "system", "content": request.system_prompt },
                    { "role": "user", "content": request.user_prompt }
                ]
            }))
            .send()
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "openai".into(),
                message: e.to_string(),
            })?;

        if !res.status().is_success() {
            return Err(DomainError::Infrastructure {
                provider: "openai".into(),
                message: format!("HTTP {} depuis OpenAI", res.status()),
            });
        }

        let parsed: OpenAiResp = res.json().await.map_err(|e| DomainError::Infrastructure {
            provider: "openai".into(),
            message: e.to_string(),
        })?;

        Ok(AiCompletionResponse {
            content: parsed
                .choices
                .into_iter()
                .next()
                .map(|c| c.message.content)
                .unwrap_or_default(),
            model: self.model.clone(),
            provider: "openai".into(),
        })
    }

    fn provider_name(&self) -> &'static str {
        "openai"
    }
}

pub struct AnthropicAdapter {
    api_key: String,
    model: String,
    http: reqwest::Client,
}

impl AnthropicAdapter {
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
            http: reqwest::Client::new(),
        }
    }
}

#[derive(Deserialize)]
struct AnthropicResp {
    content: Vec<AnthropicBlock>,
}

#[derive(Deserialize)]
struct AnthropicBlock {
    text: Option<String>,
}

#[async_trait]
impl AiProvider for AnthropicAdapter {
    async fn complete(&self, request: &AiCompletionRequest) -> DomainResult<AiCompletionResponse> {
        let res = self
            .http
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&json!({
                "model": self.model,
                "max_tokens": 2048,
                "system": request.system_prompt,
                "messages": [
                    { "role": "user", "content": request.user_prompt }
                ]
            }))
            .send()
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "anthropic".into(),
                message: e.to_string(),
            })?;

        if !res.status().is_success() {
            return Err(DomainError::Infrastructure {
                provider: "anthropic".into(),
                message: format!("HTTP {} depuis Anthropic", res.status()),
            });
        }

        let parsed: AnthropicResp = res.json().await.map_err(|e| DomainError::Infrastructure {
            provider: "anthropic".into(),
            message: e.to_string(),
        })?;

        let text = parsed
            .content
            .into_iter()
            .filter_map(|b| b.text)
            .collect::<Vec<_>>()
            .join("\n");

        Ok(AiCompletionResponse {
            content: text,
            model: self.model.clone(),
            provider: "anthropic".into(),
        })
    }

    fn provider_name(&self) -> &'static str {
        "anthropic"
    }
}
