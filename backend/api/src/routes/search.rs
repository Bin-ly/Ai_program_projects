use axum::{routing::get, Router};
use std::sync::Arc;

use crate::handlers;
use crate::routes::AppState;

pub fn routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(handlers::search::search))
        .with_state(state)
}
