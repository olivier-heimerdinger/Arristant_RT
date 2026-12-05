//! Adaptateurs de stockage binaire (ADR-0002).
//!
//! - `LocalFsStorage` : stockage sur système de fichiers local (Desktop).
//! - `RustFsS3Storage` : stockage compatible S3 / RustFS (Webservice Podman).

use async_trait::async_trait;
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::storage::BlobStorage;
use std::path::PathBuf;

pub struct LocalFsStorage {
    root: PathBuf,
}

impl LocalFsStorage {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

#[async_trait]
impl BlobStorage for LocalFsStorage {
    async fn put(&self, key: &str, bytes: &[u8], _mime_type: &str) -> DomainResult<()> {
        let target = self.root.join(key);
        if let Some(parent) = target.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| DomainError::Infrastructure {
                    provider: "local-fs".into(),
                    message: e.to_string(),
                })?;
        }
        tokio::fs::write(&target, bytes)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "local-fs".into(),
                message: e.to_string(),
            })
    }

    async fn get(&self, key: &str) -> DomainResult<Vec<u8>> {
        let target = self.root.join(key);
        tokio::fs::read(&target)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "local-fs".into(),
                message: e.to_string(),
            })
    }

    async fn delete(&self, key: &str) -> DomainResult<()> {
        let target = self.root.join(key);
        tokio::fs::remove_file(&target)
            .await
            .map_err(|e| DomainError::Infrastructure {
                provider: "local-fs".into(),
                message: e.to_string(),
            })
    }

    fn backend_name(&self) -> &'static str {
        "local-fs"
    }
}
