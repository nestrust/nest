//! Port path for upstream `packages/common/interfaces/features/custom-route-param-factory.interface`.

use super::execution_context_interface::EmptyExecutionContext;
use serde_json::Value as JsonValue;

pub type CustomRouteParamFactory<
    TData = JsonValue,
    TContext = EmptyExecutionContext,
    TResult = JsonValue,
> = fn(TData, &TContext) -> TResult;
