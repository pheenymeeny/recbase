use crate::types::RecId;
use std::time::SystemTime;

struct Label {
    id: RecId,
    project_id: RecId,
    name: String,
    color_hex: String,
    description: Option<String>
}