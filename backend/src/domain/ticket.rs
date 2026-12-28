use crate::types::RecId;
use crate::enums::TicketStatus;
use std::time::SystemTime;

struct Ticket {
    id: RecId,
    number: i32,
    project_id: RecId,
    author_id: RecId,
    title: String,
    body: Option<String>,
    status: TicketStatus,
    closed_by: Option<RecId>,
    closed_at: Option<SystemTime>,
    created_at: SystemTime,
    updated_at: SystemTime
}