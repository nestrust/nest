//! Source: nestjs-upstream/packages/core/repl/native-functions/help-repl-fn.ts.

use crate::core::repl::{ReplContext, ReplFunction};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelpReplFn;

impl HelpReplFn {
    pub fn definition(&self) -> ReplFunction {
        ReplFunction::new(
            "help",
            "Display all available REPL native functions.",
            "() => void",
        )
    }

    pub fn action(&self, ctx: &mut ReplContext) {
        let mut definitions = ctx
            .native_functions()
            .values()
            .map(|function| (function.name.clone(), function.description.clone()))
            .collect::<Vec<_>>();
        definitions.sort_by(|a, b| a.0.cmp(&b.0));

        ctx.write_to_stdout(
            "You can call .help on any function listed below (e.g.: help.help):\n\n",
        );
        for (name, description) in definitions {
            if description.is_empty() {
                ctx.write_to_stdout(format!("{name}\n"));
            } else {
                ctx.write_to_stdout(format!("{name} - {description}\n"));
            }
        }
    }
}
