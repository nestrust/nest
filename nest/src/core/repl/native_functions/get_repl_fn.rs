//! Source: nestjs-upstream/packages/core/repl/native-functions/get-repl-fn.ts.

use crate::core::metadata::InjectionToken;
use crate::core::repl::{ReplContext, ReplFunction, ReplLookupError, ReplLookupResult};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetReplFn;

impl GetReplFn {
    pub fn definition(&self) -> ReplFunction {
        ReplFunction::new(
            "get",
            "Retrieves an instance of either injectable or controller, otherwise, throws exception.",
            "(token: InjectionToken) => any",
        )
        .with_aliases(["$"])
    }

    pub fn action(
        &self,
        ctx: &ReplContext,
        token: &InjectionToken,
    ) -> Result<ReplLookupResult, ReplLookupError> {
        ctx.get(token)
    }
}
