use knowflow_core::error::AppError;
use knowflow_core::models::user::{User, UserRole};

#[derive(Clone)]
pub struct RbacService;

impl RbacService {
    pub fn new() -> Self {
        Self
    }

    pub fn check_admin(&self, user: &User) -> Result<(), AppError> {
        if UserRole::from(user.role.as_str()) != UserRole::Admin {
            return Err(AppError::Auth("Admin access required".to_string()));
        }
        Ok(())
    }

    pub fn check_owner_or_admin(&self, user: &User, owner_id: uuid::Uuid) -> Result<(), AppError> {
        if UserRole::from(user.role.as_str()) != UserRole::Admin && user.id != owner_id {
            return Err(AppError::Auth("Not authorized".to_string()));
        }
        Ok(())
    }

    pub fn can_delete_document(&self, user: &User, author_id: uuid::Uuid) -> bool {
        UserRole::from(user.role.as_str()) == UserRole::Admin || user.id == author_id
    }
}
