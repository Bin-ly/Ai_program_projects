use axum::{extract::State, Json};
use std::sync::Arc;
use knowflow_core::models::user::{CreateUserRequest as CoreCreateUser, LoginRequest as CoreLogin};
use crate::dto::response::ApiResponse;
use crate::routes::AppState;
use knowflow_core::error::AppError;
use knowflow_repository::impls::user_repo::UserRepository;

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CoreCreateUser>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let user_repo = UserRepository::new(state.db.clone());
    if user_repo.exists_by_username(&req.username).await? {
        return Err(AppError::Conflict("Username already exists".to_string()));
    }
    if user_repo.exists_by_email(&req.email).await? {
        return Err(AppError::Conflict("Email already exists".to_string()));
    }
    let password_hash = state.auth_service.password.hash_password(&req.password)?;
    let user = user_repo.create(req, password_hash).await?;
    let token = state.auth_service.jwt.generate_token(user.id)?;
    Ok(Json(ApiResponse::success(serde_json::json!({
        "token": token,
        "user": knowflow_core::models::user::UserResponse::from(user)
    }))))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CoreLogin>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let user_repo = UserRepository::new(state.db.clone());
    let user = user_repo.find_by_username(&req.username).await?
        .ok_or_else(|| AppError::Auth("Invalid credentials".to_string()))?;
    let valid = state.auth_service.password.verify_password(&req.password, &user.password_hash)?;
    if !valid {
        return Err(AppError::Auth("Invalid credentials".to_string()));
    }
    let token = state.auth_service.jwt.generate_token(user.id)?;
    Ok(Json(ApiResponse::success(serde_json::json!({
        "token": token,
        "user": knowflow_core::models::user::UserResponse::from(user)
    }))))
}
