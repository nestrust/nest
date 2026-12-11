use super::super::{repl_context::ReplContext, repl_function::ReplFunction, repl_interfaces::*};
pub struct HelpReplFn;
impl HelpReplFn {
    pub fn buildHelpMessage(definition: &ReplFnDefinition) -> String {
        format!("{} - {}", definition.name, definition.description)
    }
}
impl ReplFunction for HelpReplFn {
    fn fnDefinition(&self) -> ReplFnDefinition {
        ReplFnDefinition::new(
            "help",
            "Display all available REPL native functions.",
            "() => void",
            &[],
        )
    }
    fn action<'a>(&'a self, ctx: &'a ReplContext, args: &'a [String]) -> ReplFuture<'a> {
        Box::pin(async move {
            if !args.is_empty() {
                return Err("help expects no arguments".into());
            }
            let lines = ctx
                .nativeFunctions
                .iter()
                .map(|(name, function)| {
                    let mut d = function.fnDefinition();
                    d.name = name.clone();
                    Self::buildHelpMessage(&d)
                })
                .collect::<Vec<_>>()
                .join("\n");
            Ok(ReplValue::Text(format!(
                "Use .help <function> or <function>.help:\n\n{lines}\n"
            )))
        })
    }
}
