use std::sync::Arc;

use chrono::Utc;
use core_domain::entities::workspace::{Workspace, DEFAULT_WORKSPACE_ID};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::WorkspaceRepository;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::notes::slugify;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWorkspaceInput {
    pub name: String,
    pub is_guest: Option<bool>,
}

/// Service applicatif gérant les espaces isolés (Principal R.T. & Espaces Invités).
pub struct WorkspaceService {
    repo: Arc<dyn WorkspaceRepository>,
}

impl WorkspaceService {
    pub fn new(repo: Arc<dyn WorkspaceRepository>) -> Self {
        Self { repo }
    }

    /// Liste les espaces accessibles à l'utilisateur et provisionne automatiquement
    /// un espace invité isolé si un utilisateur Authelia se connecte pour la première fois.
    pub async fn ensure_and_list_for_user(
        &self,
        username: &str,
        display_name: Option<&str>,
        is_admin: bool,
    ) -> DomainResult<Vec<Workspace>> {
        let mut spaces = self.repo.list_for_owner(username, is_admin).await?;

        if spaces.is_empty() {
            let label = display_name.unwrap_or(username);
            let slug_base = slugify(username);
            let slug = if slug_base.is_empty() {
                format!("guest-{}", &Uuid::now_v7().to_string()[..8])
            } else {
                slug_base
            };
            let now = Utc::now();
            let ws = Workspace {
                id: Uuid::now_v7(),
                slug,
                name: format!("Espace de {label}"),
                owner_username: username.to_string(),
                is_guest: !is_admin,
                created_at: now,
                updated_at: now,
            };
            let created = self.repo.create(&ws).await?;
            spaces.push(created);
        }

        Ok(spaces)
    }

    pub async fn create_workspace(
        &self,
        owner_username: &str,
        input: CreateWorkspaceInput,
    ) -> DomainResult<Workspace> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(DomainError::Validation("Le nom de l'espace ne peut pas être vide.".into()));
        }
        let base_slug = slugify(&name);
        let slug = if self.repo.find_by_slug(&base_slug).await?.is_some() || base_slug.is_empty() {
            format!("{}-{}", if base_slug.is_empty() { "espace" } else { &base_slug }, &Uuid::now_v7().to_string()[..6])
        } else {
            base_slug
        };

        let now = Utc::now();
        let ws = Workspace {
            id: Uuid::now_v7(),
            slug,
            name,
            owner_username: owner_username.to_string(),
            is_guest: input.is_guest.unwrap_or(true),
            created_at: now,
            updated_at: now,
        };
        self.repo.create(&ws).await
    }

    /// Résout l'espace actif demandé via `X-Workspace-Id` en vérifiant que l'utilisateur y a accès.
    pub async fn resolve_active_workspace(
        &self,
        username: &str,
        display_name: Option<&str>,
        is_admin: bool,
        requested: Option<Uuid>,
    ) -> DomainResult<Uuid> {
        let allowed = self
            .ensure_and_list_for_user(username, display_name, is_admin)
            .await?;

        if let Some(req_id) = requested {
            if allowed.iter().any(|w| w.id == req_id) {
                return Ok(req_id);
            }
            return Err(DomainError::Validation(
                "Accès refusé : cet espace ne vous appartient pas.".into(),
            ));
        }

        Ok(allowed
            .first()
            .map(|w| w.id)
            .unwrap_or(DEFAULT_WORKSPACE_ID))
    }
}
