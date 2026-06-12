pub mod fulltext;
pub mod indexer;

use knowflow_repository::db::Database;

#[derive(Clone)]
pub struct SearchService {
    pub db: Database,
}

impl SearchService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }
}