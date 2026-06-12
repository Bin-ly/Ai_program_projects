pub mod jwt;
pub mod password;
pub mod rbac;

use crate::auth::jwt::JwtService;
use crate::auth::password::PasswordService;
use knowflow_core::config::AppConfig;
use knowflow_repository::cache::Cache;
use knowflow_repository::db::Database;

#[derive(Clone)]
pub struct AuthService {
    pub jwt: JwtService,
    pub password: PasswordService,
    pub db: Database,
    pub cache: Cache,
}

impl AuthService {
    pub fn new(config: AppConfig, db: Database, cache: Cache) -> Self {
        Self {
            jwt: JwtService::new(config.jwt.secret, config.jwt.expiration),
            password: PasswordService::new(),
            db,
            cache,
        }
    }
}