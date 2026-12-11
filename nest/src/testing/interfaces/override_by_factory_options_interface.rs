//! Port path for upstream `packages/testing/interfaces/override-by-factory-options.interface.ts`.

use crate::core::InjectionToken;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OverrideByFactoryOptions {
    pub inject: Vec<InjectionToken>,
}

impl OverrideByFactoryOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_inject(mut self, token: InjectionToken) -> Self {
        self.inject.push(token);
        self
    }
}
