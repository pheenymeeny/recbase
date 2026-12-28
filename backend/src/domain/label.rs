use crate::types::RecId;

struct Label {
    id: RecId,
    project_id: RecId,
    name: String,
    color_hex: String,
    description: Option<String>
}