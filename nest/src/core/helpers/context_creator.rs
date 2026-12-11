//! Source: nestjs-upstream/packages/core/helpers/context-creator.ts.

use crate::core::helpers::{ContextType, ExecutionContextHost};
use crate::core::metadata::HandlerId;

pub struct ContextCreator;

impl ContextCreator {
    pub fn create_http(
        handler: &HandlerId,
        args: impl IntoIterator<Item = impl Into<String>>,
    ) -> ExecutionContextHost {
        let mut context = ExecutionContextHost::new(args);
        context.set_handler_id(handler);
        context.set_context_type(ContextType::Http);
        context
    }
}
