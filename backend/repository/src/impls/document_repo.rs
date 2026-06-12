use crate::db::Database;
use knowflow_core::error::AppError;
use knowflow_core::models::document::{CreateDocumentRequest, Document, DocumentQuery, UpdateDocumentRequest};
use sqlx::Row;
use uuid::Uuid;

#[derive(Clone)]
pub struct DocumentRepository {
    db: Database,
}

impl DocumentRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn row_to_doc(row: &sqlx::postgres::PgRow) -> Document {
        Document {
            id: row.get("id"),
            title: row.get("title"),
            content: row.get("content"),
            summary: row.get("summary"),
            author_id: row.get("author_id"),
            category_id: row.get("category_id"),
            status: row.get("status"),
            version: row.get("version"),
            view_count: row.get("view_count"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }

    pub async fn create(&self, req: CreateDocumentRequest, author_id: Uuid) -> Result<Document, AppError> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now().naive_utc();

        let row = sqlx::query(
            r#"INSERT INTO documents (id, title, content, summary, author_id, category_id, status, version, view_count, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, 'draft', 1, 0, $7, $8)
            RETURNING id, title, content, summary, author_id, category_id, status, version, view_count, created_at, updated_at"#,
        )
        .bind(id).bind(&req.title).bind(&req.content).bind(&req.summary)
        .bind(author_id).bind(req.category_id).bind(now).bind(now)
        .fetch_one(&*self.db.pool).await?;

        Ok(Self::row_to_doc(&row))
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Document>, AppError> {
        let row = sqlx::query(
            r#"SELECT id, title, content, summary, author_id, category_id, status, version, view_count, created_at, updated_at
            FROM documents WHERE id = $1"#,
        )
        .bind(id).fetch_optional(&*self.db.pool).await?;
        Ok(row.map(|r| Self::row_to_doc(&r)))
    }

    pub async fn update(&self, id: Uuid, req: UpdateDocumentRequest) -> Result<Document, AppError> {
        let now = chrono::Utc::now().naive_utc();
        let row = sqlx::query(
            r#"UPDATE documents
            SET title = COALESCE($2, title), content = COALESCE($3, content), summary = COALESCE($4, summary),
                category_id = COALESCE($5, category_id), status = COALESCE($6, status),
                version = version + 1, updated_at = $7
            WHERE id = $1
            RETURNING id, title, content, summary, author_id, category_id, status, version, view_count, created_at, updated_at"#,
        )
        .bind(id).bind(&req.title).bind(&req.content).bind(&req.summary)
        .bind(req.category_id).bind(&req.status).bind(now)
        .fetch_one(&*self.db.pool).await?;

        Ok(Self::row_to_doc(&row))
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query("DELETE FROM documents WHERE id = $1")
            .bind(id).execute(&*self.db.pool).await?;
        Ok(())
    }

    pub async fn list(&self, query: DocumentQuery) -> Result<(Vec<Document>, i64), AppError> {
        let page = query.page.unwrap_or(1);
        let page_size = query.page_size.unwrap_or(20);
        let offset = (page - 1) * page_size;

        let keyword_pattern = query.keyword.as_ref().map(|kw| format!("%{}%", kw));

        let mut where_parts: Vec<String> = Vec::new();
        let mut param_idx = 1u32;

        if query.category_id.is_some() {
            where_parts.push(format!("category_id = ${}", param_idx));
            param_idx += 1;
        }
        if query.status.is_some() {
            where_parts.push(format!("status = ${}", param_idx));
            param_idx += 1;
        }
        if keyword_pattern.is_some() {
            where_parts.push(format!("(title ILIKE ${} OR content ILIKE ${})", param_idx, param_idx + 1));
        }

        let where_clause = if where_parts.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_parts.join(" AND "))
        };

        // Count query
        let count_sql = format!("SELECT COUNT(*) FROM documents {}", where_clause);
        let mut count_query = sqlx::query(&count_sql);
        if let Some(cid) = query.category_id { count_query = count_query.bind(cid); }
        if let Some(ref s) = query.status { count_query = count_query.bind(s); }
        if let Some(ref pattern) = keyword_pattern {
            count_query = count_query.bind(pattern).bind(pattern);
        }
        let count_row = count_query.fetch_one(&*self.db.pool).await?;
        let total: i64 = count_row.get(0);

        // List query
        let list_sql = format!(
            "SELECT id, title, content, summary, author_id, category_id, status, version, view_count, created_at, updated_at
             FROM documents {} ORDER BY updated_at DESC LIMIT {} OFFSET {}",
            where_clause, page_size, offset
        );
        let mut list_query = sqlx::query(&list_sql);
        if let Some(cid) = query.category_id { list_query = list_query.bind(cid); }
        if let Some(ref s) = query.status { list_query = list_query.bind(s); }
        if let Some(ref pattern) = keyword_pattern {
            list_query = list_query.bind(pattern).bind(pattern);
        }
        let rows = list_query.fetch_all(&*self.db.pool).await?;
        let docs = rows.iter().map(|r| Self::row_to_doc(r)).collect();

        Ok((docs, total))
    }

    pub async fn increment_view_count(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query("UPDATE documents SET view_count = view_count + 1 WHERE id = $1")
            .bind(id).execute(&*self.db.pool).await?;
        Ok(())
    }
}
