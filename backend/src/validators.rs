use regex::Regex;
use std::sync::LazyLock;

pub static ID_VALIDATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9A-Fa-f]{12}$").unwrap());
pub static USERNAME_VALIDATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9_-]{1,18}[A-Za-z0-9]$").unwrap());
pub static COLOR_HEX_VALIDATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9A-Fa-f]{6}$").unwrap());