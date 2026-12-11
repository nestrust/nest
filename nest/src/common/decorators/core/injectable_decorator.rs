use crate::common::interfaces::Scope;
use crate::core::metadata::{InjectionToken, ProviderMetadata, ProviderScope};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Injectable {
    pub scope: Option<Scope>,
}

impl Injectable {
    pub fn new() -> Self {
        Self { scope: None }
    }

    pub fn with_scope(mut self, scope: Scope) -> Self {
        self.scope = Some(scope);
        self
    }

    pub fn metadata_for(self, token: InjectionToken) -> ProviderMetadata {
        let provider = ProviderMetadata::new(token);
        match self.scope {
            Some(Scope::Request) => provider.with_scope(ProviderScope::Request),
            Some(Scope::Transient) => provider.with_scope(ProviderScope::Transient),
            Some(Scope::Default) | None => provider,
        }
    }
}

impl Default for Injectable {
    fn default() -> Self {
        Self::new()
    }
}
