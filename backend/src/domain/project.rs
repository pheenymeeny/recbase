use crate::types::RecId;
use crate::enums::Visibility;
use std::time::SystemTime;

struct Project {
    id: RecId,
    owner_id: RecId,
    name: String,
    description: Option<String>,
    visibility: Visibility,
    default_branch: String,
    size_bytes: i64,
    number_of_tickets: i32,
    number_of_proposals: i32,
    created_at: SystemTime,
    updated_at: SystemTime
}