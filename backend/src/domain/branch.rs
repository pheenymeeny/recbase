use crate::types::RecId;
use std::time::SystemTime;

struct Branch {
    id: RecId,
    project_id: RecId,
    name: String,
    head_save_id: RecId,
    created_by: RecId,
    created_at: SystemTime,
    updated_at: SystemTime
}