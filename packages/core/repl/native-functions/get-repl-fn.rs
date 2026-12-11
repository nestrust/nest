use super::super::{
    repl_context::ReplContext,
    repl_function::{ReplFunction, one_arg},
    repl_interfaces::*,
};
pub struct GetReplFn;
impl ReplFunction for GetReplFn {
    fn fnDefinition(&self) -> ReplFnDefinition {
        ReplFnDefinition::new(
            "get",
            "Retrieves an instance of either injectable or controller, otherwise throws exception.",
            "(token: InjectionToken) => Instance",
            &["$"],
        )
    }
    fn action<'a>(&'a self, ctx: &'a ReplContext, args: &'a [String]) -> ReplFuture<'a> {
        Box::pin(async move {
            let token = ctx.token(one_arg(args)?)?;
            ctx.app
                .get(&token, ctx.localOptions(&token))
                .map(ReplValue::Instance)
        })
    }
}
