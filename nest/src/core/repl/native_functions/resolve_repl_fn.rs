//! Source: nestjs-upstream/packages/core/repl/native-functions/resolve-repl-fn.ts.

use crate::core::metadata::InjectionToken;
use crate::core::repl::{ReplContext, ReplFunction, ReplLookupError, ReplLookupResult};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolveReplFn;

impl ResolveReplFn {
    pub fn definition(&self) -> ReplFunction {
        ReplFunction::new(
            "resolve",
            "Resolves transient or request-scoped instance of either injectable or controller, otherwise, throws exception.",
            "(token: InjectionToken, contextId: any) => Promise<any>",
        )
    }

    pub fn action(
        &self,
        ctx: &ReplContext,
        token: &InjectionToken,
        context_id: impl Into<String>,
    ) -> Result<ReplLookupResult, ReplLookupError> {
        ctx.resolve(token, context_id)
    }
}
