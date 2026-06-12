pub mod service;

use knowflow_repository::db::Database;

#[derive(Clone)]
pub struct CommentService {
    pub db: Database,
}

impl CommentService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }
}