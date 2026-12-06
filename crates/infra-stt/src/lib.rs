//! Adaptateurs de dictée vocale auto-hébergée (ADR-0004).
//!
//! - `WhisperSttAdapter` : Whisper (`whisper-rs` local ou `faster-whisper` Podman).
//! - `SherpaVoskSttAdapter` : Concurrent auto-hébergé léger (Sherpa-ONNX / Vosk).
//! L'implémentation audio complète sera livrée au Sprint 6.

use async_trait::async_trait;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::stt::{SpeechToText, TranscriptionResult};

pub struct WhisperSttAdapter {
    pub endpoint_or_model: String,
}

#[async_trait]
impl SpeechToText for WhisperSttAdapter {
    async fn transcribe_wav_16khz(&self, _wav_bytes: &[u8], _language: &str) -> DomainResult<TranscriptionResult> {
        Err(DomainError::NotConfigured(
            "Le module de dictée Whisper sera activé au Sprint 6.".into(),
        ))
    }

    fn provider_name(&self) -> &'static str {
        "whisper (self-hosted)"
    }
}

pub struct SherpaVoskSttAdapter {
    pub model_path: String,
}

#[async_trait]
impl SpeechToText for SherpaVoskSttAdapter {
    async fn transcribe_wav_16khz(&self, _wav_bytes: &[u8], _language: &str) -> DomainResult<TranscriptionResult> {
        Err(DomainError::NotConfigured(
            "Le module concurrent Sherpa-ONNX / Vosk sera activé au Sprint 6.".into(),
        ))
    }

    fn provider_name(&self) -> &'static str {
        "sherpa-onnx / vosk (self-hosted)"
    }
}
