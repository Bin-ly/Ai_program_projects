pub mod auth;
pub mod comment;
pub mod document;
pub mod search;
pub mod user;

use axum::Router;
use std::sync::Arc;


use knowflow_repository::cache::Cache;
use knowflow_repository::db::Database;
use knowflow_service::auth::AuthService;
use knowflow_service::comment::CommentService;
use knowflow_service::document::DocumentService;
use knowflow_service::search::SearchService;

#[derive(Clone)]
pub struct AppState {
    pub auth_service: AuthService,
    pub document_service: DocumentService,
    pub comment_service: CommentService,
    pub search_service: SearchService,
    pub db: Database,
}

pub fn create_router(db: Database, cache: Cache, config: knowflow_core::config::AppConfig) -> Router {
    let auth_service = AuthService::new(config.clone(), db.clone(), cache.clone());
    let document_service = DocumentService::new(db.clone());
    let comment_service = CommentService::new(db.clone());
    let search_service = SearchService::new(db.clone());

    let state = Arc::new(AppState {
        auth_service,
        document_service,
        comment_service,
        search_service,
        db: db.clone(),
    });

    Router::new()
        .nest("/api/auth", auth::routes(state.clone()))
        .nest("/api/users", user::routes(state.clone()))
        .nest("/api/documents", document::routes(state.clone()))
        .nest("/api/comments", comment::routes(state.clone()))
        .nest("/api/search", search::routes(state.clone()))
}
