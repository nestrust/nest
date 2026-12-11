//! Source: nestjs-upstream/packages/core/repl/repl-function.ts.

use crate::core::repl::ReplContext;
use crate::core::repl::native_functions::{
    DebugReplFn, GetReplFn, HelpReplFn, MethodsReplFn, ResolveReplFn, SelectReplFn,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplFunction {
    pub name: String,
    pub description: String,
    pub signature: String,
    pub aliases: Vec<String>,
}

impl ReplFunction {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        signature: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            signature: signature.into(),
            aliases: Vec::new(),
        }
    }

    pub fn with_aliases(mut self, aliases: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.aliases = aliases.into_iter().map(Into::into).collect();
        self
    }

    pub fn help_message(&self) -> String {
        format!(
            "{}\nInterface: {}{}\n",
            self.description, self.name, self.signature
        )
    }

    pub fn fn_definition(&self) -> ReplFnDefinition {
        ReplFnDefinition {
            name: self.name.clone(),
            aliases: self.aliases.clone(),
            description: self.description.clone(),
            signature: self.signature.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplFnDefinition {
    pub name: String,
    pub aliases: Vec<String>,
    pub description: String,
    pub signature: String,
}

pub type ReplFunctionClass = fn(&ReplContext) -> ReplFunction;

pub fn native_function_definitions() -> Vec<ReplFunction> {
    vec![
        HelpReplFn.definition(),
        GetReplFn.definition(),
        ResolveReplFn.definition(),
        SelectReplFn.definition(),
        DebugReplFn.definition(),
        MethodsReplFn.definition(),
    ]
}
