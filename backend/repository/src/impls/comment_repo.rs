use crate::db::Database;
use knowflow_core::error::AppError;
use knowflow_core::models::comment::{Comment, CreateCommentRequest};
use sqlx::Row;
use uuid::Uuid;

#[derive(Clone)]
pub struct CommentRepository {
    db: Database,
}

impl CommentRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn row_to_comment(row: &sqlx::postgres::PgRow) -> Comment {
        Comment {
            id: row.get("id"),
            document_id: row.get("document_id"),
            user_id: row.get("user_id"),
            content: row.get("content"),
            parent_id: row.get("parent_id"),
            likes: row.get("likes"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }

    pub async fn create(&self, req: CreateCommentRequest, user_id: Uuid) -> Result<Comment, AppError> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now().naive_utc();

        let row = sqlx::query(
            r#"INSERT INTO comments (id, document_id, user_id, content, parent_id, likes, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, 0, $6, $7)
            RETURNING id, document_id, user_id, content, parent_id, likes, created_at, updated_at"#,
        )
        .bind(id).bind(req.document_id).bind(user_id).bind(&req.content)
        .bind(req.parent_id).bind(now).bind(now)
        .fetch_one(&*self.db.pool).await?;

        Ok(Self::row_to_comment(&row))
    }

    pub async fn find_by_document(&self, document_id: Uuid, page: i64, page_size: i64) -> Result<(Vec<Comment>, i64), AppError> {
        let offset = (page - 1) * page_size;

        let count_row = sqlx::query("SELECT COUNT(*) FROM comments WHERE document_id = $1")
            .bind(document_id).fetch_one(&*self.db.pool).await?;
        let total: i64 = count_row.get(0);

        let rows = sqlx::query(
            r#"SELECT id, document_id, user_id, content, parent_id, likes, created_at, updated_at
            FROM comments WHERE document_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3"#,
        )
        .bind(document_id).bind(page_size).bind(offset)
        .fetch_all(&*self.db.pool).await?;

        let comments = rows.iter().map(|r| Self::row_to_comment(r)).collect();
        Ok((comments, total))
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Comment>, AppError> {
        let row = sqlx::query(
            r#"SELECT id, document_id, user_id, content, parent_id, likes, created_at, updated_at
            FROM comments WHERE id = $1"#,
        )
        .bind(id).fetch_optional(&*self.db.pool).await?;
        Ok(row.map(|r| Self::row_to_comment(&r)))
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query("DELETE FROM comments WHERE id = $1")
            .bind(id).execute(&*self.db.pool).await?;
        Ok(())
    }

    pub async fn like(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query("UPDATE comments SET likes = likes + 1 WHERE id = $1")
            .bind(id).execute(&*self.db.pool).await?;
        Ok(())
    }
}
