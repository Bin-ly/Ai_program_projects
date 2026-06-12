use crate::db::Database;
use knowflow_core::error::AppError;
use knowflow_core::models::user::{CreateUserRequest, User};
use sqlx::Row;
use uuid::Uuid;

#[derive(Clone)]
pub struct UserRepository {
    db: Database,
}

impl UserRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn row_to_user(row: &sqlx::postgres::PgRow) -> User {
        User {
            id: row.get("id"),
            username: row.get("username"),
            email: row.get("email"),
            password_hash: row.get("password_hash"),
            display_name: row.get("display_name"),
            avatar_url: row.get("avatar_url"),
            role: row.get("role"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }

    pub async fn create(&self, req: CreateUserRequest, password_hash: String) -> Result<User, AppError> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now().naive_utc();

        let row = sqlx::query(
            r#"INSERT INTO users (id, username, email, password_hash, display_name, role, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, 'user', $6, $7)
            RETURNING id, username, email, password_hash, display_name, avatar_url, role, created_at, updated_at"#,
        )
        .bind(id).bind(&req.username).bind(&req.email).bind(&password_hash)
        .bind(&req.display_name).bind(now).bind(now)
        .fetch_one(&*self.db.pool).await?;

        Ok(Self::row_to_user(&row))
    }

    pub async fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError> {
        let row = sqlx::query(
            r#"SELECT id, username, email, password_hash, display_name, avatar_url, role, created_at, updated_at
            FROM users WHERE username = $1"#,
        )
        .bind(username).fetch_optional(&*self.db.pool).await?;
        Ok(row.map(|r| Self::row_to_user(&r)))
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError> {
        let row = sqlx::query(
            r#"SELECT id, username, email, password_hash, display_name, avatar_url, role, created_at, updated_at
            FROM users WHERE id = $1"#,
        )
        .bind(id).fetch_optional(&*self.db.pool).await?;
        Ok(row.map(|r| Self::row_to_user(&r)))
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let row = sqlx::query(
            r#"SELECT id, username, email, password_hash, display_name, avatar_url, role, created_at, updated_at
            FROM users WHERE email = $1"#,
        )
        .bind(email).fetch_optional(&*self.db.pool).await?;
        Ok(row.map(|r| Self::row_to_user(&r)))
    }

    pub async fn update(&self, id: Uuid, display_name: Option<String>, avatar_url: Option<String>) -> Result<User, AppError> {
        let now = chrono::Utc::now().naive_utc();
        let row = sqlx::query(
            r#"UPDATE users SET display_name = COALESCE($2, display_name), avatar_url = COALESCE($3, avatar_url), updated_at = $4
            WHERE id = $1
            RETURNING id, username, email, password_hash, display_name, avatar_url, role, created_at, updated_at"#,
        )
        .bind(id).bind(&display_name).bind(&avatar_url).bind(now)
        .fetch_one(&*self.db.pool).await?;
        Ok(Self::row_to_user(&row))
    }

    pub async fn exists_by_username(&self, username: &str) -> Result<bool, AppError> {
        let row = sqlx::query("SELECT EXISTS(SELECT 1 FROM users WHERE username = $1)")
            .bind(username).fetch_one(&*self.db.pool).await?;
        Ok(row.get(0))
    }

    pub async fn exists_by_email(&self, email: &str) -> Result<bool, AppError> {
        let row = sqlx::query("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
            .bind(email).fetch_one(&*self.db.pool).await?;
        Ok(row.get(0))
    }
}
