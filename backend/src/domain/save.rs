use crate::types::RecId;
use std::time::SystemTime;

struct Save {
    id: RecId,
    project_id: RecId,
    branch_id: RecId,
    created_by: RecId,
    hash: String,
    tree_hash: String,
    message: Option<String>,
    ticket_id: Option<RecId>,
    authored_at: SystemTime,
    indexed_at: Option<SystemTime>
}