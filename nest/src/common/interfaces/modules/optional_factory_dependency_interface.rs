//! Port path for upstream `packages/common/interfaces/modules/optional-factory-dependency.interface`.

use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionalFactoryDependency {
    pub token: InjectionToken,
    pub optional: bool,
}

impl OptionalFactoryDependency {
    pub fn new(token: InjectionToken, optional: bool) -> Self {
        Self { token, optional }
    }
}
