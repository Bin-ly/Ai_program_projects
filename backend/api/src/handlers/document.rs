use axum::{
    extract::{Path, Query, State},
    Json,
};
use std::sync::Arc;
use uuid::Uuid;
use knowflow_core::models::document::{CreateDocumentRequest, UpdateDocumentRequest, DocumentQuery};
use crate::dto::response::ApiResponse;
use crate::middleware::auth::CurrentUser;
use crate::routes::AppState;
use knowflow_core::error::AppError;

pub async fn create_document(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Json(req): Json<CreateDocumentRequest>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let doc = state.document_service.create_document(req, current_user.user_id).await?;
    Ok(Json(ApiResponse::success(serde_json::to_value(doc).unwrap())))
}

pub async fn get_document(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let doc = state.document_service.get_document(id).await?;
    Ok(Json(ApiResponse::success(serde_json::to_value(doc).unwrap())))
}

pub async fn update_document(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateDocumentRequest>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let doc = state.document_service.update_document(id, req).await?;
    Ok(Json(ApiResponse::success(serde_json::to_value(doc).unwrap())))
}

pub async fn delete_document(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    state.document_service.delete_document(id).await?;
    Ok(Json(ApiResponse::success(serde_json::json!({"message": "Document deleted"}))))
}

pub async fn list_documents(
    State(state): State<Arc<AppState>>,
    Query(query): Query<DocumentQuery>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let result = state.document_service.list_documents(query).await?;
    Ok(Json(ApiResponse::success(serde_json::to_value(result).unwrap())))
}
