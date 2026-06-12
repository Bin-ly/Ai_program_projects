use crate::comment::CommentService;
use knowflow_core::error::AppError;
use knowflow_core::models::comment::{CommentResponse, CreateCommentRequest};
use knowflow_core::models::common::PaginatedResponse;
use uuid::Uuid;

impl CommentService {
    pub async fn create_comment(
        &self,
        req: CreateCommentRequest,
        user_id: Uuid,
    ) -> Result<CommentResponse, AppError> {
        let comment_repo = knowflow_repository::impls::comment_repo::CommentRepository::new(self.db.clone());
        let comment = comment_repo.create(req, user_id).await?;
        Ok(CommentResponse::from(comment))
    }

    pub async fn get_comments(
        &self,
        document_id: Uuid,
        page: i64,
        page_size: i64,
    ) -> Result<PaginatedResponse<CommentResponse>, AppError> {
        let comment_repo = knowflow_repository::impls::comment_repo::CommentRepository::new(self.db.clone());
        let (comments, total) = comment_repo.find_by_document(document_id, page, page_size).await?;

        Ok(PaginatedResponse {
            items: comments.into_iter().map(CommentResponse::from).collect(),
            total,
            page,
            page_size,
        })
    }

    pub async fn delete_comment(&self, id: Uuid) -> Result<(), AppError> {
        let comment_repo = knowflow_repository::impls::comment_repo::CommentRepository::new(self.db.clone());
        comment_repo.delete(id).await
    }

    pub async fn like_comment(&self, id: Uuid) -> Result<(), AppError> {
        let comment_repo = knowflow_repository::impls::comment_repo::CommentRepository::new(self.db.clone());
        comment_repo.like(id).await
    }
}