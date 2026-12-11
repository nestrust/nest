//! Token aliases from upstream `packages/microservices/tokens.ts`.

use crate::core::InjectionToken;

pub const CONTEXT: &str = "REQUEST";

pub fn context_token() -> InjectionToken {
    InjectionToken::named(CONTEXT)
}
