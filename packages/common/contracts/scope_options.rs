use super::instance::Scope;
#[derive(Debug, Clone, Copy, Default)]
pub struct ScopeOptions {
    pub scope: Option<Scope>,
    pub durable: Option<bool>,
}
pub fn getClassScope(provider: Option<&ScopeOptions>) -> Option<Scope> {
    provider.and_then(|p| p.scope)
}
