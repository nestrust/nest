use super::{
    repl_context::ReplContext,
    repl_interfaces::{ReplFnDefinition, ReplFuture},
};
pub trait ReplFunction: Send + Sync {
    fn fnDefinition(&self) -> ReplFnDefinition;
    fn action<'a>(&'a self, ctx: &'a ReplContext, args: &'a [String]) -> ReplFuture<'a>;
    fn makeHelpMessage(&self) -> String {
        let d = self.fnDefinition();
        format!("{}\nInterface: {}{}\n", d.description, d.name, d.signature)
    }
}
pub(crate) fn one_arg(args: &[String]) -> Result<&str, String> {
    match args {
        [arg] => Ok(arg),
        _ => Err("expected one token".into()),
    }
}
