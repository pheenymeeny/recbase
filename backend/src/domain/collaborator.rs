use crate::types::RecId;
use crate::enums::Privilege;
use std::time::SystemTime;

struct Collaborator {
    project_id: RecId,
    user_id: RecId,
    privilage: Privilege,
    invited_by: RecId,
    created_at: SystemTime
}