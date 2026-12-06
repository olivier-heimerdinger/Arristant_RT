use std::sync::Arc;

use core_domain::entities::project::Project;
use core_domain::entities::workspace::DEFAULT_WORKSPACE_ID;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::ProjectRepository;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectInput {
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
}

/// Service applicatif gérant le cycle de vie des projets techniques.
pub struct ProjectService {
    repo: Arc<dyn ProjectRepository>,
}

impl ProjectService {
    pub fn new(repo: Arc<dyn ProjectRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_project(&self, input: CreateProjectInput) -> DomainResult<Project> {
        self.create_project_in_workspace(DEFAULT_WORKSPACE_ID, input).await
    }

    pub async fn create_project_in_workspace(
        &self,
        workspace_id: Uuid,
        input: CreateProjectInput,
    ) -> DomainResult<Project> {
        let project = Project::new_in_workspace(
            workspace_id,
            input.key,
            input.name,
            input.description,
            input.color,
        )?;

        if self.repo.find_by_key(&project.key).await?.is_some() {
            return Err(DomainError::Conflict(format!(
                "Un projet avec la clé '{}' existe déjà.",
                project.key
            )));
        }

        self.repo.create(&project).await
    }

    pub async fn list_projects(&self) -> DomainResult<Vec<Project>> {
        self.repo.list().await
    }

    pub async fn list_projects_in_workspace(&self, workspace_id: Uuid) -> DomainResult<Vec<Project>> {
        self.repo.list_by_workspace(workspace_id).await
    }

    pub async fn delete_project(&self, id: Uuid) -> DomainResult<()> {
        let existing = self.repo.find_by_id(id).await?;
        if existing.is_none() {
            return Err(DomainError::NotFound(format!("Projet {id} introuvable.")));
        }
        self.repo.soft_delete(id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::sync::Mutex;

    struct InMemoryProjectRepo {
        items: Mutex<Vec<Project>>,
    }

    impl InMemoryProjectRepo {
        fn new() -> Self {
            Self {
                items: Mutex::new(Vec::new()),
            }
        }
    }

    #[async_trait]
    impl ProjectRepository for InMemoryProjectRepo {
        async fn create(&self, project: &Project) -> DomainResult<Project> {
            self.items.lock().unwrap().push(project.clone());
            Ok(project.clone())
        }

        async fn list(&self) -> DomainResult<Vec<Project>> {
            Ok(self
                .items
                .lock()
                .unwrap()
                .iter()
                .filter(|p| p.deleted_at.is_none())
                .cloned()
                .collect())
        }

        async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>> {
            Ok(self
                .items
                .lock()
                .unwrap()
                .iter()
                .find(|p| p.id == id && p.deleted_at.is_none())
                .cloned())
        }

        async fn find_by_key(&self, key: &str) -> DomainResult<Option<Project>> {
            Ok(self
                .items
                .lock()
                .unwrap()
                .iter()
                .find(|p| p.key == key && p.deleted_at.is_none())
                .cloned())
        }

        async fn soft_delete(&self, id: Uuid) -> DomainResult<()> {
            let mut items = self.items.lock().unwrap();
            if let Some(item) = items.iter_mut().find(|p| p.id == id) {
                item.deleted_at = Some(chrono::Utc::now());
            }
            Ok(())
        }

        fn engine_name(&self) -> &'static str {
            "in-memory"
        }
    }

    #[tokio::test]
    async fn create_and_prevent_duplicate_key() {
        let service = ProjectService::new(Arc::new(InMemoryProjectRepo::new()));

        let created = service
            .create_project(CreateProjectInput {
                key: "infra".into(),
                name: "Infrastructure".into(),
                description: Some("Socle serveurs et Podman".into()),
                color: None,
            })
            .await
            .unwrap();

        assert_eq!(created.key, "INFRA");

        let dup = service
            .create_project(CreateProjectInput {
                key: "INFRA".into(),
                name: "Autre".into(),
                description: None,
                color: None,
            })
            .await;

        assert!(matches!(dup, Err(DomainError::Conflict(_))));
    }
}
