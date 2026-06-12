use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;

use crate::handlers;
use crate::middleware::auth::auth_middleware;
use crate::routes::AppState;

pub fn routes(state: Arc<AppState>) -> Router {
    let public_routes = Router::new().route("/", get(handlers::comment::get_comments));

    let protected_routes = Router::new()
        .route("/", post(handlers::comment::create_comment))
        .route("/:id/like", post(handlers::comment::like_comment))
        .route(
            "/:id",
            axum::routing::delete(handlers::comment::delete_comment),
        )
        .layer(axum::middleware::from_fn(auth_middleware));

    public_routes.merge(protected_routes).with_state(state)
}
