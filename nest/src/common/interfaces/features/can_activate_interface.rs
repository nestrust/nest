//! Port path for upstream `packages/common/interfaces/features/can-activate.interface`.

use super::execution_context_interface::{EmptyExecutionContext, ExecutionContext};

pub trait CanActivate<C: ExecutionContext = EmptyExecutionContext> {
    fn can_activate(&self, context: &C) -> bool;
}
