//! Port path for upstream `packages/common/interfaces/exceptions/exception-filter-metadata.interface`.

use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionFilterMetadata {
    pub func: String,
    pub exception_metatypes: Vec<InjectionToken>,
}
