use axum::{extract::{Query, State}, Json};
use std::sync::Arc;
use crate::dto::response::ApiResponse;
use crate::routes::AppState;
use knowflow_core::error::AppError;
use knowflow_core::models::document::DocumentQuery;

pub async fn search(
    State(state): State<Arc<AppState>>,
    Query(query): Query<DocumentQuery>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let results = state.search_service.search_documents(query).await?;
    Ok(Json(ApiResponse::success(serde_json::to_value(results).unwrap())))
}
