//! Port path for upstream `packages/common/interfaces/modules/forward-reference.interface`.

use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardReference {
    pub forward_ref: InjectionToken,
}

impl ForwardReference {
    pub fn new(token: InjectionToken) -> Self {
        Self { forward_ref: token }
    }
}
