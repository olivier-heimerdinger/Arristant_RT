use thiserror::Error;

/// Erreurs métier standardisées d'Assistant R.T.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Ressource introuvable : {0}")]
    NotFound(String),

    #[error("Validation invalide : {0}")]
    Validation(String),

    #[error("Conflit d'état : {0}")]
    Conflict(String),

    #[error("Erreur d'infrastructure ({provider}) : {message}")]
    Infrastructure { provider: String, message: String },

    #[error("Fonctionnalité non configurée : {0}")]
    NotConfigured(String),
}

pub type DomainResult<T> = Result<T, DomainError>;
