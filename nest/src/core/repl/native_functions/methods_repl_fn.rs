//! Source: nestjs-upstream/packages/core/repl/native-functions/methods-repl-fn.ts.

use crate::core::metadata::InjectionToken;
use crate::core::repl::{ReplContext, ReplFunction};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MethodsReplFn;

impl MethodsReplFn {
    pub fn definition(&self) -> ReplFunction {
        ReplFunction::new(
            "methods",
            "Display all public methods available on a given provider or controller.",
            "(token: ClassRef | string) => void",
        )
    }

    pub fn action(&self, ctx: &mut ReplContext, token: &InjectionToken) -> Vec<String> {
        let methods = ctx.method_names_for_token(token);

        ctx.write_to_stdout("\nMethods:\n");
        for method in &methods {
            ctx.write_to_stdout(format!(" > {method}\n"));
        }
        ctx.write_to_stdout("\n");
        methods
    }
}
