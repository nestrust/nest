//! Configurable module options token generation utilities.

use crate::core::metadata::InjectionToken;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TOKEN_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn generate_options_injection_token() -> InjectionToken {
    InjectionToken::named(generate_options_injection_token_string())
}

pub fn generate_options_injection_token_string() -> String {
    format!("CONFIGURABLE_MODULE_OPTIONS[{}]", random_string_generator())
}

pub fn construct_injection_token_string(module_name: impl AsRef<str>) -> String {
    let trimmed = module_name.as_ref().trim();
    let mut snake = String::new();
    for (index, character) in trimmed.chars().enumerate() {
        if character.is_uppercase() && index > 0 {
            snake.push('_');
        }
        snake.extend(character.to_uppercase());
    }
    format!("{snake}_MODULE_OPTIONS")
}

pub(crate) fn random_string_generator() -> String {
    let counter = TOKEN_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!("{:x}", nanos ^ u128::from(counter))
}
