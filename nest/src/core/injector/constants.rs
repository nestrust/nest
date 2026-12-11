//! Source: nestjs-upstream/packages/core/injector/constants.ts.

pub const CONTROLLER_ID_KEY: &str = "CONTROLLER_ID";
pub const STATIC_CONTEXT_ID: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContextId {
    pub id: u64,
}

pub const STATIC_CONTEXT: ContextId = ContextId {
    id: STATIC_CONTEXT_ID,
};
