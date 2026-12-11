//! Port path for upstream `packages/common/interfaces/features/execution-context.interface`.

use super::arguments_host_interface::ArgumentsHost;

pub trait ExecutionContext: ArgumentsHost {
    fn get_class(&self) -> Option<&str> {
        None
    }

    fn get_handler(&self) -> Option<&str> {
        None
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmptyExecutionContext;

impl ArgumentsHost for EmptyExecutionContext {}
impl ExecutionContext for EmptyExecutionContext {}
