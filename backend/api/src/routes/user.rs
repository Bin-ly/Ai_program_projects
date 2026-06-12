use axum::{routing::get, Router};
use std::sync::Arc;

use crate::handlers;
use crate::middleware::auth::auth_middleware;
use crate::routes::AppState;

pub fn routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/me", get(handlers::user::get_current_user))
        .layer(axum::middleware::from_fn(auth_middleware))
        .with_state(state)
}
