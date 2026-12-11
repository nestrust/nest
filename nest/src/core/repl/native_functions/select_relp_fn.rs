//! Source: nestjs-upstream/packages/core/repl/native-functions/select-repl-fn.ts.

use crate::core::metadata::ModuleId;
use crate::core::repl::{ReplContext, ReplFunction, ReplLookupError};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectReplFn;

impl SelectReplFn {
    pub fn definition(&self) -> ReplFunction {
        ReplFunction::new(
            "select",
            "Allows navigating through the modules tree, for example, to pull out a specific instance from the selected module.",
            "(token: DynamicModule | ClassRef) => INestApplicationContext",
        )
    }

    pub fn action(
        &self,
        ctx: &ReplContext,
        module: &ModuleId,
    ) -> Result<ReplContext, ReplLookupError> {
        ctx.select(module)
    }
}
