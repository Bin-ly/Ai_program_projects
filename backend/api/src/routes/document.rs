use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;

use crate::handlers;
use crate::middleware::auth::auth_middleware;
use crate::routes::AppState;

pub fn routes(state: Arc<AppState>) -> Router {
    let public_routes = Router::new()
        .route("/", get(handlers::document::list_documents))
        .route("/:id", get(handlers::document::get_document));

    let protected_routes = Router::new()
        .route("/", post(handlers::document::create_document))
        .route("/:id", put(handlers::document::update_document))
        .route("/:id", delete(handlers::document::delete_document))
        .layer(axum::middleware::from_fn(auth_middleware));

    public_routes.merge(protected_routes).with_state(state)
}
