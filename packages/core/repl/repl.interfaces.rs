use super::repl_context::ReplContext;
use crate::{
    injector::abstract_instance_resolver::InstanceResult,
    nest_application_context::NestApplicationContext,
};
use std::{future::Future, pin::Pin, sync::Arc};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplFnDefinition {
    pub name: String,
    pub aliases: Vec<String>,
    pub description: String,
    pub signature: String,
}
impl ReplFnDefinition {
    pub fn new(name: &str, description: &str, signature: &str, aliases: &[&str]) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            signature: signature.into(),
            aliases: aliases.iter().map(|s| s.to_string()).collect(),
        }
    }
}
#[derive(Clone)]
pub enum ReplValue {
    Text(String),
    Instance(InstanceResult),
    Context(NestApplicationContext),
    Empty,
}
pub type ReplFuture<'a> = Pin<Box<dyn Future<Output = Result<ReplValue, String>> + Send + 'a>>;
pub type ReplFunctionClass =
    Arc<dyn Fn() -> Arc<dyn super::repl_function::ReplFunction> + Send + Sync>;
pub type ReplAction = for<'a> fn(&'a ReplContext, &'a [String]) -> ReplFuture<'a>;
