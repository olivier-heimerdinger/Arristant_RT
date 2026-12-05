use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::DomainResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionResult {
    pub text: String,
    pub language: String,
    pub provider: String,
    pub duration_ms: u64,
}

/// Port de dictée vocale auto-hébergée (Whisper ou concurrent Sherpa-ONNX / Vosk).
#[async_trait]
pub trait SpeechToText: Send + Sync {
    async fn transcribe_wav_16khz(&self, wav_bytes: &[u8], language: &str) -> DomainResult<TranscriptionResult>;
    fn provider_name(&self) -> &'static str;
}
