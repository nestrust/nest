//! Port path for upstream `packages/common/interfaces/scope-options.interface`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Default,
    Transient,
    Request,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeOptions {
    pub scope: Scope,
    pub durable: bool,
}
