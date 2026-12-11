//! Port path for upstream `packages/common/interfaces/modules/provider.interface`.

use crate::common::interfaces::scope_options_interface::Scope;
use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassProvider {
    pub provide: InjectionToken,
    pub use_class: InjectionToken,
    pub scope: Option<Scope>,
}

impl ClassProvider {
    pub fn new(provide: InjectionToken, use_class: InjectionToken) -> Self {
        Self {
            provide,
            use_class,
            scope: None,
        }
    }

    pub fn with_scope(mut self, scope: Scope) -> Self {
        self.scope = Some(scope);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueProvider<T> {
    pub provide: InjectionToken,
    pub use_value: T,
}

impl<T> ValueProvider<T> {
    pub fn new(provide: InjectionToken, use_value: T) -> Self {
        Self { provide, use_value }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactoryProvider {
    pub provide: InjectionToken,
    pub inject: Vec<InjectionToken>,
    pub scope: Option<Scope>,
}

impl FactoryProvider {
    pub fn new(provide: InjectionToken) -> Self {
        Self {
            provide,
            inject: Vec::new(),
            scope: None,
        }
    }

    pub fn with_inject(mut self, token: InjectionToken) -> Self {
        self.inject.push(token);
        self
    }

    pub fn with_scope(mut self, scope: Scope) -> Self {
        self.scope = Some(scope);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingProvider {
    pub provide: InjectionToken,
    pub use_existing: InjectionToken,
}

impl ExistingProvider {
    pub fn new(provide: InjectionToken, use_existing: InjectionToken) -> Self {
        Self {
            provide,
            use_existing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderDefinition<T = String> {
    Token(InjectionToken),
    Class(ClassProvider),
    Value(ValueProvider<T>),
    Factory(FactoryProvider),
    Existing(ExistingProvider),
}

impl<T> ProviderDefinition<T> {
    pub fn token(&self) -> &InjectionToken {
        match self {
            Self::Token(token) => token,
            Self::Class(provider) => &provider.provide,
            Self::Value(provider) => &provider.provide,
            Self::Factory(provider) => &provider.provide,
            Self::Existing(provider) => &provider.provide,
        }
    }
}
