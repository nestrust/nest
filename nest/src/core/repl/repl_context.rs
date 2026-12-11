//! Source: nestjs-upstream/packages/core/repl/repl-context.ts.

use std::collections::{BTreeMap, HashMap};

use crate::core::metadata::{
    InjectionToken, MetadataRegistry, MetadataScanner, ModuleId, PrototypeMetadata,
};
use crate::core::repl::{
    ReplFunction, ReplLogger, ReplObject, ReplPropertyDescriptor, ReplValue,
    native_function_definitions,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplContext {
    exports: Vec<String>,
    debug_registry: Vec<ModuleDebugEntry>,
    global_scope: ReplObject,
    native_functions: BTreeMap<String, ReplFunction>,
    token_modules: HashMap<InjectionToken, ModuleId>,
    method_prototypes: HashMap<InjectionToken, PrototypeMetadata>,
    selected_module: Option<ModuleId>,
    output: String,
    logger: ReplLogger,
}

impl ReplContext {
    pub fn add_export(&mut self, name: impl Into<String>) {
        self.exports.push(name.into());
    }

    pub fn exports(&self) -> &[String] {
        &self.exports
    }

    pub fn from_metadata(registry: &MetadataRegistry) -> Self {
        let mut context = Self::default();
        context.initialize_native_functions();

        for module in registry.modules() {
            let module_name = module.id.as_str().to_owned();
            context.add_export(module_name.clone());
            context.global_scope.define_property(
                module_name.clone(),
                ReplPropertyDescriptor::non_writable(ReplValue::Module(module.id.clone())),
            );

            let controllers = module
                .controllers
                .iter()
                .filter_map(|controller| {
                    context.register_token(module.id.clone(), controller.token.clone(), true)
                })
                .collect();
            let providers = module
                .providers
                .iter()
                .filter_map(|provider| {
                    context.register_token(module.id.clone(), provider.token.clone(), false)
                })
                .collect();
            let methods = module
                .controllers
                .iter()
                .flat_map(|controller| registry.controller_routes(controller))
                .map(|route| route.handler_id.method_name().to_owned())
                .collect();

            context.debug_registry.push(ModuleDebugEntry {
                module: module.id.clone(),
                controllers,
                providers,
                methods,
            });
        }

        context
    }

    pub fn with_method_prototype(
        mut self,
        token: InjectionToken,
        prototype: PrototypeMetadata,
    ) -> Self {
        self.method_prototypes.insert(token, prototype);
        self
    }

    pub fn global_scope(&self) -> &ReplObject {
        &self.global_scope
    }

    pub fn native_functions(&self) -> &BTreeMap<String, ReplFunction> {
        &self.native_functions
    }

    pub fn debug_registry(&self) -> &[ModuleDebugEntry] {
        &self.debug_registry
    }

    pub fn write_to_stdout(&mut self, text: impl AsRef<str>) {
        self.output.push_str(text.as_ref());
    }

    pub fn output(&self) -> &str {
        &self.output
    }

    pub fn clear_output(&mut self) {
        self.output.clear();
    }

    pub fn logger(&self) -> &ReplLogger {
        &self.logger
    }

    pub fn logger_mut(&mut self) -> &mut ReplLogger {
        &mut self.logger
    }

    pub fn get(&self, token: &InjectionToken) -> Result<ReplLookupResult, ReplLookupError> {
        let module = self.find_token_module(token)?;
        Ok(ReplLookupResult {
            token: token.clone(),
            module,
            selected_module: self.selected_module.clone(),
            context_id: None,
            transient_or_request_scoped: false,
        })
    }

    pub fn resolve(
        &self,
        token: &InjectionToken,
        context_id: impl Into<String>,
    ) -> Result<ReplLookupResult, ReplLookupError> {
        let module = self.find_token_module(token)?;
        Ok(ReplLookupResult {
            token: token.clone(),
            module,
            selected_module: self.selected_module.clone(),
            context_id: Some(context_id.into()),
            transient_or_request_scoped: true,
        })
    }

    pub fn select(&self, module: &ModuleId) -> Result<Self, ReplLookupError> {
        if !self
            .debug_registry
            .iter()
            .any(|entry| &entry.module == module)
        {
            return Err(ReplLookupError::ModuleNotFound(module.clone()));
        }

        let mut selected = self.clone();
        selected.selected_module = Some(module.clone());
        Ok(selected)
    }

    pub fn selected_module(&self) -> Option<&ModuleId> {
        self.selected_module.as_ref()
    }

    pub fn method_names_for_token(&self, token: &InjectionToken) -> Vec<String> {
        if let Some(prototype) = self.method_prototypes.get(token) {
            let mut scanner = MetadataScanner::new();
            return scanner.get_all_method_names(token.label(), prototype);
        }

        self.debug_registry
            .iter()
            .flat_map(|entry| {
                entry
                    .controllers
                    .iter()
                    .filter(move |controller| &controller.token == token)
                    .flat_map(move |_| entry.methods.clone())
            })
            .collect()
    }

    fn initialize_native_functions(&mut self) {
        for function in native_function_definitions() {
            self.register_native_function(function);
        }
    }

    fn register_native_function(&mut self, function: ReplFunction) {
        self.register_function_into_global_scope(&function);
        for alias in function.aliases.clone() {
            let mut alias_function = function.clone();
            alias_function.name = alias;
            alias_function.aliases.clear();
            self.register_function_into_global_scope(&alias_function);
            self.native_functions
                .insert(alias_function.name.clone(), alias_function);
        }
        self.native_functions
            .insert(function.name.clone(), function);
    }

    fn register_function_into_global_scope(&mut self, function: &ReplFunction) {
        self.global_scope.define_property(
            function.name.clone(),
            ReplPropertyDescriptor {
                value: ReplValue::Function(function.name.clone()),
                enumerable: true,
                configurable: false,
                writable: true,
                getter: Some(format!("{}.help", function.name)),
                setter: None,
            },
        );
    }

    fn register_token(
        &mut self,
        module: ModuleId,
        token: InjectionToken,
        controller: bool,
    ) -> Option<DebugToken> {
        let stringified = stringify_token(&token);
        if stringified == module.as_str() || stringified.ends_with("ApplicationConfig") {
            return None;
        }

        self.token_modules
            .entry(token.clone())
            .or_insert_with(|| module.clone());
        if !self.global_scope.properties().contains_key(&stringified) {
            self.global_scope.define_property(
                stringified.clone(),
                ReplPropertyDescriptor::non_writable(ReplValue::Token(token.clone())),
            );
        }

        if !controller && stringified.ends_with("ModuleRef") {
            return None;
        }

        Some(DebugToken {
            label: stringified,
            token,
        })
    }

    fn find_token_module(&self, token: &InjectionToken) -> Result<ModuleId, ReplLookupError> {
        self.token_modules
            .get(token)
            .cloned()
            .ok_or_else(|| ReplLookupError::TokenNotFound(token.clone()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplLookupResult {
    pub token: InjectionToken,
    pub module: ModuleId,
    pub selected_module: Option<ModuleId>,
    pub context_id: Option<String>,
    pub transient_or_request_scoped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplLookupError {
    TokenNotFound(InjectionToken),
    ModuleNotFound(ModuleId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugToken {
    pub label: String,
    pub token: InjectionToken,
}

impl DebugToken {
    pub fn new(token: InjectionToken) -> Self {
        Self {
            label: stringify_token(&token),
            token,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDebugEntry {
    pub module: ModuleId,
    pub controllers: Vec<DebugToken>,
    pub providers: Vec<DebugToken>,
    pub methods: Vec<String>,
}

pub(crate) fn write_collection(ctx: &mut ReplContext, title: &str, tokens: &[DebugToken]) {
    if tokens.is_empty() {
        return;
    }

    ctx.write_to_stdout(format!(" - {title}:\n"));
    for token in tokens {
        ctx.write_to_stdout(format!("  - {}\n", token.label));
    }
}

fn stringify_token(token: &InjectionToken) -> String {
    match token {
        InjectionToken::Type { name, .. } => (*name).to_owned(),
        InjectionToken::Named(name) => format!("\"{name}\""),
    }
}
