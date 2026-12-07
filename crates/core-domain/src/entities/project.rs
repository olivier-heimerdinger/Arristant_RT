use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::workspace::DEFAULT_WORKSPACE_ID;
use crate::error::{DomainError, DomainResult};

/// Un projet regroupe un périmètre technique (produit, chantier infra, client interne).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: Uuid,
    #[serde(default = "default_workspace_id")]
    pub workspace_id: Uuid,
    pub folder_id: Option<Uuid>,
    /// Clé courte en majuscules servant de préfixe aux tickets (ex: `INFRA`, `ERP`).
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

fn default_workspace_id() -> Uuid {
    DEFAULT_WORKSPACE_ID
}

impl Project {
    /// Crée et valide un nouveau projet dans un espace donné avec un UUID v7.
    pub fn new_in_workspace(
        workspace_id: Uuid,
        key: String,
        name: String,
        description: Option<String>,
        color: Option<String>,
    ) -> DomainResult<Self> {
        let mut p = Self::new(key, name, description, color)?;
        p.workspace_id = workspace_id;
        Ok(p)
    }

    /// Crée et valide un nouveau projet avec un UUID v7 triable chronologiquement.
    pub fn new(key: String, name: String, description: Option<String>, color: Option<String>) -> DomainResult<Self> {
        let normalized_key = key.trim().to_uppercase();
        if normalized_key.len() < 2 || normalized_key.len() > 10 || !normalized_key.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(DomainError::Validation(
                "La clé projet doit contenir entre 2 et 10 caractères alphanumériques.".into(),
            ));
        }

        let trimmed_name = name.trim().to_string();
        if trimmed_name.is_empty() {
            return Err(DomainError::Validation("Le nom du projet ne peut pas être vide.".into()));
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::now_v7(),
            workspace_id: DEFAULT_WORKSPACE_ID,
            folder_id: None,
            key: normalized_key,
            name: trimmed_name,
            description: description.map(|d| d.trim().to_string()).filter(|d| !d.is_empty()),
            color: color.unwrap_or_else(|| "#1e87f0".to_string()),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_new_normalizes_key_and_sets_defaults() {
        let project = Project::new(" infra ".into(), "Infrastructure Core".into(), None, None).unwrap();
        assert_eq!(project.key, "INFRA");
        assert_eq!(project.name, "Infrastructure Core");
        assert_eq!(project.color, "#1e87f0");
        assert!(project.deleted_at.is_none());
    }

    #[test]
    fn project_new_rejects_invalid_key() {
        let err = Project::new("A".into(), "Projet".into(), None, None).unwrap_err();
        assert!(matches!(err, DomainError::Validation(_)));
    }

    #[test]
    fn project_new_rejects_empty_name() {
        let err = Project::new("INFRA".into(), "   ".into(), None, None).unwrap_err();
        assert!(matches!(err, DomainError::Validation(_)));
    }
}
