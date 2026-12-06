//! Adaptateurs de dictée vocale auto-hébergée (ADR-0004).
//!
//! - `WhisperSttAdapter` : API compatible `/v1/audio/transcriptions` (Speaches / faster-whisper-server en Podman).
//! - `SherpaVoskSttAdapter` : Concurrent auto-hébergé léger (Vosk / Sherpa-ONNX HTTP gateway).

use std::time::Instant;

use async_trait::async_trait;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::stt::{SpeechToText, TranscriptionResult};
use reqwest::multipart::{Form, Part};
use serde::Deserialize;

#[derive(Deserialize)]
struct SttTextResponse {
    text: String,
}

pub struct WhisperSttAdapter {
    base_url: String,
    model: String,
    http: reqwest::Client,
}

impl WhisperSttAdapter {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            model: model.into(),
            http: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl SpeechToText for WhisperSttAdapter {
    async fn transcribe_wav_16khz(&self, wav_bytes: &[u8], language: &str) -> DomainResult<TranscriptionResult> {
        let started = Instant::now();
        let part = Part::bytes(wav_bytes.to_vec())
            .file_name("dictation.webm")
            .mime_str("audio/webm")
            .map_err(|e| DomainError::Infrastructure {
                provider: "whisper".into(),
                message: e.to_string(),
            })?;

        let form = Form::new()
            .part("file", part)
            .text("model", self.model.clone())
            .text("language", language.to_string());

        let url = format!("{}/v1/audio/transcriptions", self.base_url);
        let res = self
            .http
            .post(url)
            .multipart(form)
            .send()
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "whisper".into(),
                message: e.to_string(),
            })?;

        if !res.status().is_success() {
            return Err(DomainError::Infrastructure {
                provider: "whisper".into(),
                message: format!("HTTP {} depuis Whisper/Speaches", res.status()),
            });
        }

        let parsed: SttTextResponse = res.json().await.map_err(|e| DomainError::Infrastructure {
            provider: "whisper".into(),
            message: e.to_string(),
        })?;

        Ok(TranscriptionResult {
            text: parsed.text.trim().to_string(),
            language: language.to_string(),
            provider: "whisper (self-hosted)".into(),
            duration_ms: started.elapsed().as_millis() as u64,
        })
    }

    fn provider_name(&self) -> &'static str {
        "whisper (self-hosted)"
    }
}

pub struct SherpaVoskSttAdapter {
    base_url: String,
    http: reqwest::Client,
}

impl SherpaVoskSttAdapter {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl SpeechToText for SherpaVoskSttAdapter {
    async fn transcribe_wav_16khz(&self, wav_bytes: &[u8], language: &str) -> DomainResult<TranscriptionResult> {
        let started = Instant::now();
        let url = format!("{}/transcribe?lang={language}", self.base_url);
        let res = self
            .http
            .post(url)
            .body(wav_bytes.to_vec())
            .send()
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "vosk".into(),
                message: e.to_string(),
            })?;

        if !res.status().is_success() {
            return Err(DomainError::Infrastructure {
                provider: "vosk".into(),
                message: format!("HTTP {} depuis le serveur Vosk/Sherpa-ONNX", res.status()),
            });
        }

        let parsed: SttTextResponse = res.json().await.map_err(|e| DomainError::Infrastructure {
            provider: "vosk".into(),
            message: e.to_string(),
        })?;

        Ok(TranscriptionResult {
            text: parsed.text.trim().to_string(),
            language: language.to_string(),
            provider: "sherpa-onnx / vosk (self-hosted)".into(),
            duration_ms: started.elapsed().as_millis() as u64,
        })
    }

    fn provider_name(&self) -> &'static str {
        "sherpa-onnx / vosk (self-hosted)"
    }
}
