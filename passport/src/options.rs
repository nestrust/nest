use serde::{Deserialize, Serialize};

/// Rust equivalent of upstream `defaultOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefaultOptions {
    pub session: bool,
    pub property: String,
}

pub fn defaultOptions() -> DefaultOptions {
    DefaultOptions {
        session: false,
        property: "user".to_string(),
    }
}
