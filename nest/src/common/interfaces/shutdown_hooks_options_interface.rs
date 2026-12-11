//! Port path for upstream `packages/common/interfaces/shutdown-hooks-options.interface`.

use crate::common::enums::ShutdownSignal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShutdownHooksOptions {
    pub signals: Vec<ShutdownSignal>,
}
