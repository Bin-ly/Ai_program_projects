use nanoid::nanoid;
use uuid::Uuid;

pub fn generate_uuid() -> Uuid {
    Uuid::new_v4()
}

pub fn generate_short_id() -> String {
    nanoid!(10)
}

pub fn now_timestamp() -> chrono::NaiveDateTime {
    chrono::Utc::now().naive_utc()
}
