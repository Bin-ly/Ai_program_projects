use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::headers::{authorization::Bearer, Authorization, HeaderMapExt};
use knowflow_core::error::AppError;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct CurrentUser {
    pub user_id: Uuid,
}

impl<S: Send + Sync> FromRequestParts<S> for CurrentUser {
    type Rejection = AppError;

    fn from_request_parts<'life0, 'life1, 'async_trait>(
        parts: &'life0 mut Parts,
        _state: &'life1 S,
    ) -> ::core::pin::Pin<Box<dyn ::core::future::Future<Output = Result<Self, Self::Rejection>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
    {
        Box::pin(async move {
            let Authorization(bearer): Authorization<Bearer> = parts
                .headers
                .typed_get::<Authorization<Bearer>>()
                .ok_or_else(|| AppError::Auth("Missing authorization header".to_string()))?;

            let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
            let jwt_service = knowflow_service::auth::jwt::JwtService::new(jwt_secret, 86400);
            let user_id = jwt_service.verify_token(bearer.token())?;
            Ok(CurrentUser { user_id })
        })
    }
}

pub async fn auth_middleware(
    mut req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, AppError> {
    let Authorization(bearer): Authorization<Bearer> = req
        .headers()
        .typed_get::<Authorization<Bearer>>()
        .ok_or_else(|| AppError::Auth("Missing authorization header".to_string()))?;

    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let jwt_service = knowflow_service::auth::jwt::JwtService::new(jwt_secret, 86400);
    let user_id = jwt_service.verify_token(bearer.token())?;

    req.extensions_mut().insert(CurrentUser { user_id });
    Ok(next.run(req).await)
}
