use crate::document::DocumentService;
use knowflow_core::error::AppError;
use knowflow_core::models::common::PaginatedResponse;
use knowflow_core::models::document::{DocumentQuery, DocumentResponse};
use knowflow_repository::impls::document_repo::DocumentRepository;
use uuid::Uuid;

impl DocumentService {
    pub async fn get_document(&self, id: Uuid) -> Result<DocumentResponse, AppError> {
        let doc_repo = DocumentRepository::new(self.db.clone());
        let doc = doc_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("Document not found".to_string()))?;

        doc_repo.increment_view_count(id).await?;

        Ok(DocumentResponse::from(doc))
    }

    pub async fn list_documents(
        &self,
        query: DocumentQuery,
    ) -> Result<PaginatedResponse<DocumentResponse>, AppError> {
        let doc_repo = DocumentRepository::new(self.db.clone());
        let (docs, total) = doc_repo.list(query.clone()).await?;

        let page = query.page.unwrap_or(1);
        let page_size = query.page_size.unwrap_or(20);

        Ok(PaginatedResponse {
            items: docs.into_iter().map(DocumentResponse::from).collect(),
            total,
            page,
            page_size,
        })
    }
}
