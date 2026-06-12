pub mod create;
pub mod delete;
pub mod query;
pub mod update;
pub mod version;

use knowflow_repository::db::Database;

#[derive(Clone)]
pub struct DocumentService {
    pub db: Database,
}

impl DocumentService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }
}