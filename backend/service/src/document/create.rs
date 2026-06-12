use crate::document::DocumentService;
use knowflow_core::error::AppError;
use knowflow_core::models::document::{CreateDocumentRequest, DocumentResponse};
use uuid::Uuid;

impl DocumentService {
    pub async fn create_document(
        &self,
        req: CreateDocumentRequest,
        author_id: Uuid,
    ) -> Result<DocumentResponse, AppError> {
        let doc_repo = knowflow_repository::impls::document_repo::DocumentRepository::new(self.db.clone());
        let doc = doc_repo.create(req, author_id).await?;
        Ok(DocumentResponse::from(doc))
    }
}