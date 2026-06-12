use crate::search::SearchService;
use knowflow_core::error::AppError;
use knowflow_core::models::document::{DocumentQuery, DocumentResponse};

impl SearchService {
    pub async fn search_documents(
        &self,
        query: DocumentQuery,
    ) -> Result<Vec<DocumentResponse>, AppError> {
        // TODO: Implement Elasticsearch integration
        // For now, fallback to database search
        let doc_repo = knowflow_repository::impls::document_repo::DocumentRepository::new(self.db.clone());
        let (docs, _) = doc_repo.list(query).await?;

        Ok(docs.into_iter().map(DocumentResponse::from).collect())
    }
}