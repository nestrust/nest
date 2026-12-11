use super::get_class_scope::ScopeOptions;
pub fn isDurable(provider: Option<&ScopeOptions>) -> Option<bool> {
    provider.and_then(|p| p.durable)
}
