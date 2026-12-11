//! Port path for upstream `packages/common/interfaces/modules/introspection-result.interface`.

use crate::common::interfaces::scope_options_interface::Scope;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntrospectionResult {
    pub scope: Scope,
}
