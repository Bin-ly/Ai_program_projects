use axum::{extract::State, Json};
use std::sync::Arc;
use crate::dto::response::ApiResponse;
use crate::middleware::auth::CurrentUser;
use crate::routes::AppState;
use knowflow_core::error::AppError;
use knowflow_repository::impls::user_repo::UserRepository;

pub async fn get_current_user(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let user_repo = UserRepository::new(state.db.clone());
    let user = user_repo.find_by_id(current_user.user_id).await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
    Ok(Json(ApiResponse::success(serde_json::to_value(
        knowflow_core::models::user::UserResponse::from(user)
    ).unwrap())))
}
