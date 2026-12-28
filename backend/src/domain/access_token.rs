use crate::types::RecId;
use std::time::SystemTime;

struct AccessToken {
    id: RecId,
    user_id: RecId,
    token_hash: String,
    last_used_at: SystemTime,
    expires_at: Option<SystemTime>,
    revoked_at: Option<SystemTime>,
    created_at: SystemTime,
}