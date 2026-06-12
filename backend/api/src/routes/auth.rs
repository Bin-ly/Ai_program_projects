use axum::{routing::post, Router};
use std::sync::Arc;

use crate::handlers;
use crate::routes::AppState;

pub fn routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/register", post(handlers::auth::register))
        .route("/login", post(handlers::auth::login))
        .with_state(state)
}
