use super::super::{repl_context::ReplContext, repl_function::ReplFunction, repl_interfaces::*};
pub struct ResolveReplFn;
impl ReplFunction for ResolveReplFn {
    fn fnDefinition(&self) -> ReplFnDefinition {
        ReplFnDefinition::new(
            "resolve",
            "Resolves transient or request-scoped instance of injectable or controller.",
            "(token: InjectionToken, contextId?: string) => Future<Instance>",
            &[],
        )
    }
    fn action<'a>(&'a self, ctx: &'a ReplContext, args: &'a [String]) -> ReplFuture<'a> {
        Box::pin(async move {
            let (token, context) = match args {
                [token] => (token, None),
                [token, id] => (token, Some(ctx.context(id)?)),
                _ => return Err("expected token and optional context".into()),
            };
            let token = ctx.token(token)?;
            ctx.app
                .resolve(&token, context, ctx.localOptions(&token))
                .await
                .map(ReplValue::Instance)
        })
    }
}
