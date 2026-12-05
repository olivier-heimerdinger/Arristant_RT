use async_trait::async_trait;

use crate::error::DomainResult;

/// Port de stockage binaire (système de fichiers local en Desktop, RustFS S3 en Webservice).
#[async_trait]
pub trait BlobStorage: Send + Sync {
    async fn put(&self, key: &str, bytes: &[u8], mime_type: &str) -> DomainResult<()>;
    async fn get(&self, key: &str) -> DomainResult<Vec<u8>>;
    async fn delete(&self, key: &str) -> DomainResult<()>;
    fn backend_name(&self) -> &'static str;
}
