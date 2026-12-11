//! Source: nestjs-upstream/packages/core/helpers/get-class-scope.ts.

use crate::common::interfaces::Scope;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScopeOptionsMetadata {
    pub scope: Option<Scope>,
    pub durable: Option<bool>,
}

impl ScopeOptionsMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_scope(mut self, scope: Scope) -> Self {
        self.scope = Some(scope);
        self
    }

    pub fn durable(mut self, durable: bool) -> Self {
        self.durable = Some(durable);
        self
    }
}

/// Minimal reflected class identity used by `get-class-scope.ts`,
/// `is-durable.ts`, and handler metadata keying.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassMetadata {
    name: String,
    controller_id: Option<String>,
    scope_options: Option<ScopeOptionsMetadata>,
}

impl ClassMetadata {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            controller_id: None,
            scope_options: None,
        }
    }

    pub fn with_controller_id(mut self, controller_id: impl Into<String>) -> Self {
        self.controller_id = Some(controller_id.into());
        self
    }

    pub fn with_scope_options(mut self, scope_options: ScopeOptionsMetadata) -> Self {
        self.scope_options = Some(scope_options);
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn controller_key(&self) -> &str {
        self.controller_id.as_deref().unwrap_or(&self.name)
    }

    pub(crate) fn scope_options(&self) -> Option<ScopeOptionsMetadata> {
        self.scope_options
    }
}

/// Port of upstream `helpers/get-class-scope.ts`.
pub fn get_class_scope(provider: &ClassMetadata) -> Option<Scope> {
    provider.scope_options().and_then(|metadata| metadata.scope)
}
