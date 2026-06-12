use crate::document::DocumentService;
use knowflow_core::error::AppError;
use knowflow_core::models::document::{DocumentResponse, UpdateDocumentRequest};
use uuid::Uuid;

impl DocumentService {
    pub async fn update_document(
        &self,
        id: Uuid,
        req: UpdateDocumentRequest,
    ) -> Result<DocumentResponse, AppError> {
        let doc_repo = knowflow_repository::impls::document_repo::DocumentRepository::new(self.db.clone());
        let doc = doc_repo.update(id, req).await?;
        Ok(DocumentResponse::from(doc))
    }
}