use crate::types::RecId;
use std::time::SystemTime;

struct User {
    id: RecId,
    username: String,
    email: Option<String>,
    password_hash: Option<String>,
    display_name: Option<String>,
    bio: Option<String>,
    is_active: bool,
    failed_login_count: i8,
    locked_until: Option<SystemTime>,
    last_active: SystemTime,
    created_at: SystemTime,
    updated_at: SystemTime,
}