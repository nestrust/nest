//! Port path for upstream `packages/common/interfaces/exceptions/rpc-exception-filter-metadata.interface`.

use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcExceptionFilterMetadata {
    pub func: String,
    pub exception_metatypes: Vec<InjectionToken>,
}
