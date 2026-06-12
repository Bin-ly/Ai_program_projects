use crate::document::DocumentService;
use knowflow_core::error::AppError;
use uuid::Uuid;

impl DocumentService {
    pub async fn delete_document(&self, id: Uuid) -> Result<(), AppError> {
        let doc_repo = knowflow_repository::impls::document_repo::DocumentRepository::new(self.db.clone());
        doc_repo.delete(id).await
    }
}