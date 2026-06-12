use knowflow_core::error::AppError;

impl super::DocumentService {
    pub async fn get_document_versions(&self, _id: uuid::Uuid) -> Result<Vec<i32>, AppError> {
        // TODO: Implement document version history
        // This would require a document_versions table
        Ok(vec![])
    }
}