//! Source: nestjs-upstream/packages/core/repl/native-functions/debug-repl-fn.ts.

use crate::core::repl::{ReplContext, ReplFunction, write_collection};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DebugReplFn;

impl DebugReplFn {
    pub fn definition(&self) -> ReplFunction {
        ReplFunction::new(
            "debug",
            "Print all registered modules as a list together with their controllers and providers.\nIf the argument is passed in, for example, \"debug(MyModule)\" then it will only print components of this specific module.",
            "(moduleCls?: ClassRef | string) => void",
        )
    }

    pub fn action(&self, ctx: &mut ReplContext, module: Option<&str>) -> Option<String> {
        ctx.write_to_stdout("\n");
        let entries = match module {
            Some(module) => ctx
                .debug_registry()
                .iter()
                .filter(|entry| entry.module.as_str() == module)
                .cloned()
                .collect::<Vec<_>>(),
            None => ctx.debug_registry().to_vec(),
        };

        if entries.is_empty() {
            if let Some(name) = module {
                let message = format!("\"{name}\" has not been found in the modules registry");
                ctx.logger_mut().debug(message.clone());
                return Some(message);
            }
            return None;
        }

        for entry in entries {
            ctx.write_to_stdout(format!("{}:\n", entry.module.as_str()));
            write_collection(ctx, "controllers", &entry.controllers);
            write_collection(ctx, "providers", &entry.providers);
        }
        ctx.write_to_stdout("\n");
        None
    }
}
