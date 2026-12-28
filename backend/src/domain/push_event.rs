use crate::types::RecId;
use std::time::SystemTime;

struct PushEvents {
    id: RecId,
    project_id: RecId,
    user_id: RecId,
    branch_id: RecId,
    old_save_id: Option<RecId>,
    new_save_id: RecId,
    save_count: i32,
    pushed_at: SystemTime
}