//! Port path for upstream `packages/common/interfaces/features/nest-interceptor.interface`.

use super::execution_context_interface::{EmptyExecutionContext, ExecutionContext};

pub trait NestInterceptor<C: ExecutionContext = EmptyExecutionContext> {
    type Output;

    fn intercept(&self, context: &C) -> Self::Output;
}
