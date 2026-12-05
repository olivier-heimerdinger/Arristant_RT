use serde::{Deserialize, Serialize};

/// État de santé des composants actifs de l'architecture duale.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SystemHealth {
    pub status: String,
    pub version: String,
    pub runtime: String,
    pub database_engine: String,
    pub search_engine: String,
    pub storage_backend: String,
    pub stt_provider: String,
    pub ai_provider: String,
}

impl SystemHealth {
    pub fn ok(
        runtime: impl Into<String>,
        database_engine: impl Into<String>,
        search_engine: impl Into<String>,
        storage_backend: impl Into<String>,
        stt_provider: impl Into<String>,
        ai_provider: impl Into<String>,
    ) -> Self {
        Self {
            status: "ok".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            runtime: runtime.into(),
            database_engine: database_engine.into(),
            search_engine: search_engine.into(),
            storage_backend: storage_backend.into(),
            stt_provider: stt_provider.into(),
            ai_provider: ai_provider.into(),
        }
    }
}
