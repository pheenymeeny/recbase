use crate::types::RecId;
use crate::enums::ProposalStatus;
use std::time::SystemTime;

struct Proposals {
    id: RecId,
    project_id: RecId,
    number: i32,
    author_id: RecId,
    title: String,
    body: String,
    source_branch_id: RecId,
    target_branch_id: RecId,
    base_save_id: RecId,
    head_save_id: RecId,
    status: ProposalStatus,
    closed_by: Option<RecId>,
    merged_by: Option<RecId>,
    merge_save_id: Option<RecId>,
    merged_at: Option<SystemTime>,
    closed_at: Option<SystemTime>,
    created_at: SystemTime,
    updated_at: SystemTime
}