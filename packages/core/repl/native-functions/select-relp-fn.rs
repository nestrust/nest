use super::super::{
    repl_context::ReplContext,
    repl_function::{ReplFunction, one_arg},
    repl_interfaces::*,
};
pub struct SelectReplFn;
impl ReplFunction for SelectReplFn {
    fn fnDefinition(&self) -> ReplFnDefinition {
        ReplFnDefinition::new(
            "select",
            "Navigate the module tree and select a registered module.",
            "(module: string) => NestApplicationContext",
            &[],
        )
    }
    fn action<'a>(&'a self, ctx: &'a ReplContext, args: &'a [String]) -> ReplFuture<'a> {
        Box::pin(async move {
            ctx.app
                .selectByKey(&ctx.moduleKey(one_arg(args)?)?)
                .map(ReplValue::Context)
        })
    }
}
