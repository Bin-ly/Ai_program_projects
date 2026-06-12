use axum::{
    extract::{Path, Query, State},
    Json,
};
use std::sync::Arc;
use uuid::Uuid;
use knowflow_core::models::comment::CreateCommentRequest;
use crate::dto::response::ApiResponse;
use crate::middleware::auth::CurrentUser;
use crate::routes::AppState;
use knowflow_core::error::AppError;

pub async fn create_comment(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Json(req): Json<CreateCommentRequest>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let comment = state.comment_service.create_comment(req, current_user.user_id).await?;
    Ok(Json(ApiResponse::success(serde_json::to_value(comment).unwrap())))
}

pub async fn get_comments(
    State(state): State<Arc<AppState>>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let document_id = params.get("document_id")
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| AppError::BadRequest("document_id is required".to_string()))?;
    let page = params.get("page").and_then(|p| p.parse().ok()).unwrap_or(1);
    let page_size = params.get("page_size").and_then(|p| p.parse().ok()).unwrap_or(20);
    let result = state.comment_service.get_comments(document_id, page, page_size).await?;
    Ok(Json(ApiResponse::success(serde_json::to_value(result).unwrap())))
}

pub async fn delete_comment(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    state.comment_service.delete_comment(id).await?;
    Ok(Json(ApiResponse::success(serde_json::json!({"message": "Comment deleted"}))))
}

pub async fn like_comment(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    state.comment_service.like_comment(id).await?;
    Ok(Json(ApiResponse::success(serde_json::json!({"message": "Comment liked"}))))
}
