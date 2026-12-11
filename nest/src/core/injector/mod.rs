//! Dependency injection container helpers and container state.

pub mod abstract_instance_resolver;
pub mod compiler;
pub mod constants;
pub mod container;
pub mod helpers;
pub mod injector;
pub mod inquirer;
pub mod instance_links_host;
pub mod instance_loader;
pub mod instance_wrapper;
pub mod internal_core_module;
pub mod internal_providers_storage;
pub mod lazy_module_loader;
pub mod module;
pub mod module_ref;
pub mod modules_container;
pub mod opaque_key_factory;
pub mod settlement_signal;
pub mod topology_tree;

pub use abstract_instance_resolver::AbstractInstanceResolver;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::common::{
    interfaces::{ProviderDefinition, Scope},
    services::{LogLevel, LoggerService},
};
use crate::core::helpers::HttpAdapterHost;
use crate::core::inspector::InitializeOnPreviewAllowlist;
use crate::core::metadata::{
    DependencyMetadata, InjectionToken, MetadataRegistry, ModuleId, ModuleMetadata,
    ProviderFactoryKind, ProviderMetadata, ProviderScope,
};
use crate::core::services::Reflector;
use sha2::{Digest, Sha256};

pub const INQUIRER: &str = "INQUIRER";
pub const REQUEST: &str = "REQUEST";
pub const REQUEST_CONTEXT_ID: &str = "REQUEST_CONTEXT_ID";
pub const REFLECTOR: &str = "Reflector";
pub const MODULE_REF: &str = "ModuleRef";
pub const MODULES_CONTAINER: &str = "ModulesContainer";
pub const HTTP_ADAPTER_HOST: &str = "HttpAdapterHost";
pub const LAZY_MODULE_LOADER: &str = "LazyModuleLoader";
pub const EXTERNAL_CONTEXT_CREATOR: &str = "ExternalContextCreator";
pub const SERIALIZED_GRAPH: &str = "SerializedGraph";
pub const CONTROLLER_ID_KEY: &str = "CONTROLLER_ID";
pub const STATIC_CONTEXT_ID: u64 = 1;

static MODULE_OPAQUE_RANDOM_COUNTER: AtomicU64 = AtomicU64::new(0);
static APPLICATION_ID_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContextId {
    pub id: u64,
}

pub const STATIC_CONTEXT: ContextId = ContextId {
    id: STATIC_CONTEXT_ID,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestContainer {
    modules: ModulesContainer,
    metadata: MetadataRegistry,
    providers: HashMap<InjectionToken, InstanceWrapper>,
}

impl NestContainer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn modules(&self) -> &ModulesContainer {
        &self.modules
    }

    pub fn metadata(&self) -> &MetadataRegistry {
        &self.metadata
    }

    pub fn metadata_mut(&mut self) -> &mut MetadataRegistry {
        &mut self.metadata
    }

    pub fn register_module(&mut self, module: ModuleMetadata) {
        for provider in &module.providers {
            self.providers.insert(
                provider.token.clone(),
                InstanceWrapper::pending(provider.token.clone())
                    .with_scope(provider.scope)
                    .with_factory_kind(provider.factory_kind)
                    .with_dependencies(provider.dependencies.iter().map(|dep| dep.token.clone())),
            );
        }
        self.modules.add_module(module.clone());
        self.metadata.register_module(module);
    }

    pub fn register_dynamic_module(&mut self, module: DynamicModuleMetadata) {
        self.register_module(module.module);
    }

    pub fn register_value(&mut self, token: InjectionToken) {
        self.providers
            .insert(token.clone(), InstanceWrapper::resolved(token));
    }

    pub fn get_provider(&self, token: &InjectionToken) -> Option<&InstanceWrapper> {
        self.providers.get(token)
    }

    pub fn get_provider_mut(&mut self, token: &InjectionToken) -> Option<&mut InstanceWrapper> {
        self.providers.get_mut(token)
    }

    pub fn contains_provider(&self, token: &InjectionToken) -> bool {
        self.providers.contains_key(token)
    }

    pub fn provider_tokens(&self) -> impl Iterator<Item = &InjectionToken> {
        self.providers.keys()
    }

    pub fn module_ref(&self) -> ModuleRef<'_> {
        ModuleRef::new(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulesContainer {
    application_id: String,
    names: Vec<String>,
    modules: HashMap<ModuleId, ModuleMetadata>,
    rpc_targets: Vec<String>,
}

impl Default for ModulesContainer {
    fn default() -> Self {
        Self {
            application_id: next_application_id(),
            names: Vec::new(),
            modules: HashMap::new(),
            rpc_targets: Vec::new(),
        }
    }
}

impl ModulesContainer {
    pub fn application_id(&self) -> &str {
        &self.application_id
    }

    pub fn add(&mut self, name: impl Into<String>) {
        self.names.push(name.into());
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn add_module(&mut self, module: ModuleMetadata) {
        self.names.push(module.id.as_str().to_owned());
        self.modules.insert(module.id.clone(), module);
    }

    pub fn get(&self, id: &ModuleId) -> Option<&ModuleMetadata> {
        self.modules.get(id)
    }

    pub fn get_by_id(&self, id: &str) -> Option<&ModuleMetadata> {
        self.modules
            .values()
            .find(|module| module.id.as_str() == id)
    }

    pub fn values(&self) -> impl Iterator<Item = &ModuleMetadata> {
        self.modules.values()
    }

    pub fn ordered_values(&self) -> impl Iterator<Item = &ModuleMetadata> {
        self.names
            .iter()
            .filter_map(|name| self.modules.get(&ModuleId::named(name.clone())))
    }

    pub fn add_rpc_target(&mut self, target: impl Into<String>) {
        self.rpc_targets.push(target.into());
    }

    pub fn rpc_targets(&self) -> &[String] {
        &self.rpc_targets
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Injector;

impl Injector {
    pub fn lookup<'a>(
        &self,
        container: &'a NestContainer,
        token: &InjectionToken,
    ) -> Result<&'a InstanceWrapper, InjectorError> {
        container
            .get_provider(token)
            .ok_or_else(|| InjectorError::ProviderNotFound(token.clone()))
    }

    pub fn assert_no_circular_dependencies(
        &self,
        container: &NestContainer,
    ) -> Result<(), InjectorError> {
        for token in container.provider_tokens() {
            let mut stack = Vec::new();
            detect_cycle(container, token, &mut stack)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceLoader;

impl InstanceLoader {
    pub fn load(&self, container: &mut NestContainer) -> InstanceLoadReport {
        let tokens = container.provider_tokens().cloned().collect::<Vec<_>>();
        let mut resolved = Vec::new();
        for token in tokens {
            if let Some(wrapper) = container.get_provider_mut(&token) {
                wrapper.mark_resolved();
                resolved.push(token);
            }
        }
        InstanceLoadReport { resolved }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceLoadReport {
    pub resolved: Vec<InjectionToken>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceWrapper {
    pub token: Option<InjectionToken>,
    resolved: bool,
    dependencies: Vec<InjectionToken>,
    scope: ProviderScope,
    factory_kind: ProviderFactoryKind,
    dependency_tree_static: bool,
    static_transient_instances: Vec<InstanceWrapper>,
}

impl InstanceWrapper {
    pub fn pending(token: InjectionToken) -> Self {
        Self {
            token: Some(token),
            resolved: false,
            dependencies: Vec::new(),
            scope: ProviderScope::default(),
            factory_kind: ProviderFactoryKind::default(),
            dependency_tree_static: true,
            static_transient_instances: Vec::new(),
        }
    }

    pub fn resolved(token: InjectionToken) -> Self {
        Self {
            token: Some(token),
            resolved: true,
            dependencies: Vec::new(),
            scope: ProviderScope::default(),
            factory_kind: ProviderFactoryKind::default(),
            dependency_tree_static: true,
            static_transient_instances: Vec::new(),
        }
    }

    pub fn is_resolved(&self) -> bool {
        self.resolved
    }

    pub fn mark_resolved(&mut self) {
        self.resolved = true;
    }

    pub fn dependencies(&self) -> &[InjectionToken] {
        &self.dependencies
    }

    pub fn scope(&self) -> ProviderScope {
        self.scope
    }

    pub fn factory_kind(&self) -> ProviderFactoryKind {
        self.factory_kind
    }

    pub fn is_transient(&self) -> bool {
        self.scope == ProviderScope::Transient
    }

    pub fn is_dependency_tree_static(&self) -> bool {
        self.dependency_tree_static
    }

    pub fn static_transient_instances(&self) -> &[InstanceWrapper] {
        &self.static_transient_instances
    }

    pub fn with_dependencies(
        mut self,
        dependencies: impl IntoIterator<Item = InjectionToken>,
    ) -> Self {
        self.dependencies = dependencies.into_iter().collect();
        self
    }

    pub fn with_scope(mut self, scope: ProviderScope) -> Self {
        self.scope = scope;
        if scope == ProviderScope::Request {
            self.dependency_tree_static = false;
        }
        self
    }

    pub fn with_factory_kind(mut self, factory_kind: ProviderFactoryKind) -> Self {
        self.factory_kind = factory_kind;
        self
    }

    pub fn with_dependency_tree_static(mut self, dependency_tree_static: bool) -> Self {
        self.dependency_tree_static = dependency_tree_static;
        self
    }

    pub fn with_static_transient_instance(mut self, instance: InstanceWrapper) -> Self {
        self.static_transient_instances.push(instance);
        self
    }
}

pub fn is_class_provider<T>(provider: &ProviderDefinition<T>) -> bool {
    matches!(provider, ProviderDefinition::Class(_))
}

pub fn is_value_provider<T>(provider: &ProviderDefinition<T>) -> bool {
    matches!(provider, ProviderDefinition::Value(_))
}

pub fn is_factory_provider<T>(provider: &ProviderDefinition<T>) -> bool {
    matches!(provider, ProviderDefinition::Factory(_))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SilentLogger;

impl LoggerService for SilentLogger {
    fn log(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn error(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn warn(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn debug(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn verbose(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn fatal(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn set_log_levels(&self, _levels: Vec<LogLevel>) {}
}

pub fn get_transient_instances(
    instances: &[(InjectionToken, InstanceWrapper)],
) -> Vec<InstanceWrapper> {
    instances
        .iter()
        .filter(|(_, wrapper)| wrapper.is_dependency_tree_static())
        .flat_map(|(_, wrapper)| wrapper.static_transient_instances().iter().cloned())
        .collect()
}

pub fn get_non_transient_instances(
    instances: &[(InjectionToken, InstanceWrapper)],
) -> Vec<InstanceWrapper> {
    instances
        .iter()
        .filter(|(_, wrapper)| wrapper.is_dependency_tree_static() && !wrapper.is_transient())
        .map(|(_, wrapper)| wrapper.clone())
        .collect()
}

pub fn inquirer_provider() -> ProviderMetadata {
    ProviderMetadata::new(InjectionToken::named(INQUIRER))
        .with_scope(ProviderScope::Transient)
        .with_factory_kind(ProviderFactoryKind::Factory)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettlementSignal {
    refs: HashSet<String>,
    completed: bool,
    settled: Option<Result<(), String>>,
}

impl SettlementSignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn complete(&mut self) {
        self.completed = true;
        self.settled = Some(Ok(()));
    }

    pub fn error(&mut self, err: impl Into<String>) {
        self.completed = true;
        self.settled = Some(Err(err.into()));
    }

    pub fn as_result(&self) -> Option<Result<(), &str>> {
        self.settled
            .as_ref()
            .map(|result| result.as_ref().map(|_| ()).map_err(String::as_str))
    }

    pub fn insert_ref(&mut self, wrapper_id: impl Into<String>) {
        self.refs.insert(wrapper_id.into());
    }

    pub fn is_cycle(&self, wrapper_id: &str) -> bool {
        !self.completed && self.refs.contains(wrapper_id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleRef<'a> {
    container: &'a NestContainer,
    module_id: Option<ModuleId>,
}

impl<'a> ModuleRef<'a> {
    pub fn new(container: &'a NestContainer) -> Self {
        Self {
            container,
            module_id: None,
        }
    }

    pub fn for_module(container: &'a NestContainer, module_id: ModuleId) -> Self {
        Self {
            container,
            module_id: Some(module_id),
        }
    }

    pub fn module_id(&self) -> Option<&ModuleId> {
        self.module_id.as_ref()
    }

    pub fn get(&self, token: &InjectionToken) -> Option<&'a InstanceWrapper> {
        self.container.get_provider(token)
    }

    pub fn has(&self, token: &InjectionToken) -> bool {
        self.container.contains_provider(token)
    }

    pub fn find(
        &self,
        token: &InjectionToken,
        options: ModuleRefGetOrResolveOptions<'_>,
    ) -> Result<ModuleRefLookup, InjectorError> {
        let instance_links_host = InstanceLinksHost::from_container(self.container);
        let module_id = options.module_id.or(self.module_id.as_ref());
        match instance_links_host.get_with_options(
            token,
            InstanceLinksGetOptions {
                module_id,
                each: options.each,
            },
        )? {
            InstanceLinksLookup::One(link) => {
                Ok(ModuleRefLookup::One(pluck_static_instance(token, link)?))
            }
            InstanceLinksLookup::Many(links) => links
                .into_iter()
                .map(|link| pluck_static_instance(token, link))
                .collect::<Result<Vec<_>, _>>()
                .map(ModuleRefLookup::Many),
        }
    }

    pub fn introspect(&self, token: &InjectionToken) -> Result<IntrospectionResult, InjectorError> {
        let instance_links_host = InstanceLinksHost::from_container(self.container);
        let link = instance_links_host.get(token)?;
        let scope = if !link.wrapper_ref.is_dependency_tree_static() {
            ProviderScope::Request
        } else if link.wrapper_ref.is_transient() {
            ProviderScope::Transient
        } else {
            ProviderScope::Singleton
        };

        Ok(IntrospectionResult { scope })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModuleRefGetOrResolveOptions<'a> {
    pub module_id: Option<&'a ModuleId>,
    pub each: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleRefLookup {
    One(InstanceWrapper),
    Many(Vec<InstanceWrapper>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntrospectionResult {
    pub scope: ProviderScope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostCollection {
    Providers,
    Controllers,
    Injectables,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceLink {
    pub token: InjectionToken,
    pub wrapper_ref: InstanceWrapper,
    pub collection: HostCollection,
    pub module_id: ModuleId,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstanceLinksHost {
    instance_links: HashMap<InjectionToken, Vec<InstanceLink>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstanceLinksGetOptions<'a> {
    pub module_id: Option<&'a ModuleId>,
    pub each: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstanceLinksLookup {
    One(InstanceLink),
    Many(Vec<InstanceLink>),
}

impl InstanceLinksHost {
    pub fn from_container(container: &NestContainer) -> Self {
        let mut host = Self::default();
        host.initialize(container);
        host
    }

    pub fn get(&self, token: &InjectionToken) -> Result<InstanceLink, InjectorError> {
        match self.get_with_options(token, InstanceLinksGetOptions::default())? {
            InstanceLinksLookup::One(link) => Ok(link),
            InstanceLinksLookup::Many(_) => unreachable!("default lookup returns one link"),
        }
    }

    pub fn get_with_options(
        &self,
        token: &InjectionToken,
        options: InstanceLinksGetOptions<'_>,
    ) -> Result<InstanceLinksLookup, InjectorError> {
        let links = self
            .instance_links
            .get(token)
            .ok_or_else(|| InjectorError::UnknownElement(token.label().to_owned()))?;

        if options.each {
            return Ok(InstanceLinksLookup::Many(links.clone()));
        }

        let link = if let Some(module_id) = options.module_id {
            links.iter().find(|item| &item.module_id == module_id)
        } else {
            links.last()
        };

        link.cloned()
            .map(InstanceLinksLookup::One)
            .ok_or_else(|| InjectorError::UnknownElement(token.label().to_owned()))
    }

    pub fn module_for(&self, token: &InjectionToken) -> Option<&ModuleId> {
        self.instance_links
            .get(token)
            .and_then(|links| links.last())
            .map(|link| &link.module_id)
    }

    pub fn links_for(&self, token: &InjectionToken) -> Option<&[InstanceLink]> {
        self.instance_links.get(token).map(Vec::as_slice)
    }

    fn initialize(&mut self, container: &NestContainer) {
        for module in container.modules().ordered_values() {
            for provider in &module.providers {
                let wrapper = container
                    .get_provider(&provider.token)
                    .cloned()
                    .unwrap_or_else(|| InstanceWrapper::pending(provider.token.clone()))
                    .with_scope(provider.scope)
                    .with_factory_kind(provider.factory_kind)
                    .with_dependencies(provider.dependencies.iter().map(|dep| dep.token.clone()));
                self.add_link(
                    wrapper,
                    provider.token.clone(),
                    &module.id,
                    HostCollection::Providers,
                );
            }
            for controller in &module.controllers {
                self.add_link(
                    InstanceWrapper::pending(controller.token.clone()),
                    controller.token.clone(),
                    &module.id,
                    HostCollection::Controllers,
                );
            }
        }
    }

    fn add_link(
        &mut self,
        wrapper_ref: InstanceWrapper,
        token: InjectionToken,
        module_id: &ModuleId,
        collection: HostCollection,
    ) {
        let link = InstanceLink {
            token: token.clone(),
            wrapper_ref,
            collection,
            module_id: module_id.clone(),
        };
        self.instance_links.entry(token).or_default().push(link);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InternalCoreModule;

impl InternalCoreModule {
    pub fn module_metadata() -> ModuleMetadata {
        ModuleMetadata::new(ModuleId::of::<InternalCoreModule>())
            .global()
            .with_provider(ProviderMetadata::new(InjectionToken::of::<Reflector>()))
            .with_provider(
                ProviderMetadata::new(InjectionToken::named(REFLECTOR))
                    .with_factory_kind(ProviderFactoryKind::Existing)
                    .with_dependency(DependencyMetadata::required(
                        InjectionToken::of::<Reflector>(),
                    )),
            )
            .with_provider(request_provider())
            .with_provider(inquirer_provider())
            .with_export(InjectionToken::of::<Reflector>())
            .with_export(InjectionToken::named(REFLECTOR))
            .with_export(InjectionToken::named(REQUEST))
            .with_export(InjectionToken::named(INQUIRER))
    }

    pub fn register<T>(providers: &[ProviderDefinition<T>]) -> DynamicModuleMetadata {
        let mut module = Self::module_metadata();
        for provider in providers {
            let metadata = provider_definition_to_metadata(provider);
            module.exports.push(metadata.token.clone());
            module.providers.push(metadata);
        }
        DynamicModuleMetadata { module }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InternalCoreModuleFactory;

impl InternalCoreModuleFactory {
    pub fn create<T>(
        _container: &NestContainer,
        _http_adapter_host: &HttpAdapterHost<T>,
        _module_overrides: Option<&[ModuleOverride]>,
    ) -> DynamicModuleMetadata {
        InitializeOnPreviewAllowlist::add(InjectionToken::of::<InternalCoreModule>());
        InternalCoreModule::register::<String>(&[
            ProviderDefinition::Factory(crate::common::interfaces::FactoryProvider::new(
                InjectionToken::named(EXTERNAL_CONTEXT_CREATOR),
            )),
            ProviderDefinition::Factory(crate::common::interfaces::FactoryProvider::new(
                InjectionToken::named(MODULES_CONTAINER),
            )),
            ProviderDefinition::Value(crate::common::interfaces::ValueProvider::new(
                InjectionToken::named(HTTP_ADAPTER_HOST),
                HTTP_ADAPTER_HOST.to_owned(),
            )),
            ProviderDefinition::Factory(crate::common::interfaces::FactoryProvider::new(
                InjectionToken::named(LAZY_MODULE_LOADER),
            )),
            ProviderDefinition::Factory(crate::common::interfaces::FactoryProvider::new(
                InjectionToken::named(SERIALIZED_GRAPH),
            )),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleOverride {
    pub module_to_replace: ModuleId,
    pub new_module: ModuleId,
}

pub fn request_provider() -> ProviderMetadata {
    ProviderMetadata::new(InjectionToken::named(REQUEST))
        .with_scope(ProviderScope::Request)
        .with_factory_kind(ProviderFactoryKind::Factory)
}

pub fn provider_definition_to_metadata<T>(provider: &ProviderDefinition<T>) -> ProviderMetadata {
    match provider {
        ProviderDefinition::Token(token) => ProviderMetadata::new(token.clone()),
        ProviderDefinition::Class(provider) => {
            let mut metadata = ProviderMetadata::new(provider.provide.clone())
                .with_factory_kind(ProviderFactoryKind::Type)
                .with_dependency(DependencyMetadata::required(provider.use_class.clone()));
            if let Some(scope) = provider.scope {
                metadata = metadata.with_scope(provider_scope_from_common(scope));
            }
            metadata
        }
        ProviderDefinition::Value(provider) => ProviderMetadata::new(provider.provide.clone())
            .with_factory_kind(ProviderFactoryKind::Value),
        ProviderDefinition::Factory(provider) => {
            let mut metadata = ProviderMetadata::new(provider.provide.clone())
                .with_factory_kind(ProviderFactoryKind::Factory);
            if let Some(scope) = provider.scope {
                metadata = metadata.with_scope(provider_scope_from_common(scope));
            }
            for token in &provider.inject {
                metadata = metadata.with_dependency(DependencyMetadata::required(token.clone()));
            }
            metadata
        }
        ProviderDefinition::Existing(provider) => ProviderMetadata::new(provider.provide.clone())
            .with_factory_kind(ProviderFactoryKind::Existing)
            .with_dependency(DependencyMetadata::required(provider.use_existing.clone())),
    }
}

fn provider_scope_from_common(scope: Scope) -> ProviderScope {
    match scope {
        Scope::Default => ProviderScope::Singleton,
        Scope::Transient => ProviderScope::Transient,
        Scope::Request => ProviderScope::Request,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicModuleMetadata {
    pub module: ModuleMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicModuleBuilder {
    module: ModuleMetadata,
}

impl DynamicModuleBuilder {
    pub fn new(module: ModuleMetadata) -> Self {
        Self { module }
    }

    pub fn import(mut self, module: ModuleId) -> Self {
        self.module.imports.push(module);
        self
    }

    pub fn export(mut self, token: InjectionToken) -> Self {
        self.module.exports.push(token);
        self
    }

    pub fn global(mut self) -> Self {
        self.module.global = true;
        self
    }

    pub fn build(self) -> DynamicModuleMetadata {
        DynamicModuleMetadata {
            module: self.module,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpaqueTokenValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Class(String),
    Function(String),
    Symbol(String),
    Array(Vec<OpaqueTokenValue>),
    Object(BTreeMap<String, OpaqueTokenValue>),
}

impl OpaqueTokenValue {
    pub fn object(
        entries: impl IntoIterator<Item = (impl Into<String>, OpaqueTokenValue)>,
    ) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    pub fn stringify(&self) -> String {
        match self {
            Self::Null => "null".to_owned(),
            Self::Bool(value) => value.to_string(),
            Self::Number(value) => value.clone(),
            Self::String(value) | Self::Class(value) | Self::Function(value) => json_string(value),
            Self::Symbol(description) => json_string(&format!("Symbol({description})")),
            Self::Array(values) => format!(
                "[{}]",
                values
                    .iter()
                    .map(Self::stringify)
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Self::Object(values) => format!(
                "{{{}}}",
                values
                    .iter()
                    .map(|(key, value)| format!("{}:{}", json_string(key), value.stringify()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicModuleOpaqueMetadata {
    value: OpaqueTokenValue,
}

impl DynamicModuleOpaqueMetadata {
    pub fn new(value: OpaqueTokenValue) -> Self {
        Self { value }
    }

    pub fn from_module(module: &ModuleMetadata) -> Self {
        let providers = module
            .providers
            .iter()
            .map(|provider| OpaqueTokenValue::String(provider.token.label().to_owned()))
            .collect();
        let exports = module
            .exports
            .iter()
            .map(|token| OpaqueTokenValue::String(token.label().to_owned()))
            .collect();
        Self::new(OpaqueTokenValue::object([
            ("imports", module_ids_value(&module.imports)),
            ("providers", OpaqueTokenValue::Array(providers)),
            ("exports", OpaqueTokenValue::Array(exports)),
            ("global", OpaqueTokenValue::Bool(module.global)),
        ]))
    }

    pub fn stringify(&self) -> String {
        self.value.stringify()
    }
}

pub trait ModuleOpaqueKeyFactory {
    fn create_for_static(&mut self, module_cls: &ModuleId, original_ref: Option<&str>) -> String;

    fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
        original_ref: &str,
    ) -> String;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ByReferenceModuleKeyGenerationStrategy {
    #[default]
    Random,
    Shallow,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ByReferenceModuleOpaqueKeyFactory {
    key_generation_strategy: ByReferenceModuleKeyGenerationStrategy,
    module_ids_by_ref: HashMap<String, String>,
}

impl ByReferenceModuleOpaqueKeyFactory {
    pub fn new() -> Self {
        Self {
            key_generation_strategy: ByReferenceModuleKeyGenerationStrategy::Random,
            module_ids_by_ref: HashMap::new(),
        }
    }

    pub fn shallow() -> Self {
        Self {
            key_generation_strategy: ByReferenceModuleKeyGenerationStrategy::Shallow,
            module_ids_by_ref: HashMap::new(),
        }
    }

    pub fn with_strategy(strategy: ByReferenceModuleKeyGenerationStrategy) -> Self {
        Self {
            key_generation_strategy: strategy,
            module_ids_by_ref: HashMap::new(),
        }
    }

    fn get_or_create_module_id(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: Option<&DynamicModuleOpaqueMetadata>,
        original_ref: &str,
    ) -> String {
        if let Some(module_id) = self.module_ids_by_ref.get(original_ref) {
            return module_id.clone();
        }

        let module_id = match self.key_generation_strategy {
            ByReferenceModuleKeyGenerationStrategy::Random => generate_random_string(),
            ByReferenceModuleKeyGenerationStrategy::Shallow => {
                let source = dynamic_metadata.map_or_else(
                    || module_cls.as_str().to_owned(),
                    |metadata| format!("{}{}", module_cls.as_str(), metadata.stringify()),
                );
                format!("{}:{}", generate_random_string(), sha256_hex(&source))
            }
        };
        self.module_ids_by_ref
            .insert(original_ref.to_owned(), module_id.clone());
        module_id
    }
}

impl ModuleOpaqueKeyFactory for ByReferenceModuleOpaqueKeyFactory {
    fn create_for_static(&mut self, module_cls: &ModuleId, original_ref: Option<&str>) -> String {
        let original_ref = original_ref.unwrap_or_else(|| module_cls.as_str());
        self.get_or_create_module_id(module_cls, None, original_ref)
    }

    fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
        original_ref: &str,
    ) -> String {
        self.get_or_create_module_id(module_cls, Some(dynamic_metadata), original_ref)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeepHashedModuleOpaqueKeyFactory {
    module_ids_cache: HashMap<ModuleId, String>,
    module_token_cache: HashMap<String, String>,
    last_serialization_warning: Option<String>,
}

impl DeepHashedModuleOpaqueKeyFactory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_for_static(&mut self, module_cls: &ModuleId) -> String {
        let module_id = self.get_module_id(module_cls);
        let module_name = self.get_module_name(module_cls);
        let key = format!("{module_id}_{module_name}");
        if let Some(token) = self.module_token_cache.get(&key) {
            return token.clone();
        }

        let hash = sha256_hex(&key);
        self.module_token_cache.insert(key, hash.clone());
        hash
    }

    pub fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
    ) -> String {
        let module_id = self.get_module_id(module_cls);
        let module_name = self.get_module_name(module_cls);
        let opaque_token = OpaqueTokenValue::object([
            ("id", OpaqueTokenValue::String(module_id)),
            ("module", OpaqueTokenValue::String(module_name.clone())),
            ("dynamic", dynamic_metadata.value.clone()),
        ]);
        let start = Instant::now();
        let opaque_token_string = self.get_stringified_opaque_token(Some(&opaque_token));
        let time_spent = start.elapsed();
        if time_spent.as_millis() > 10 {
            self.last_serialization_warning = Some(format!(
                "The module \"{module_name}\" is taking {:.2}ms to serialize, this may be caused by larger objects statically assigned to the module. Consider changing the \"moduleIdGeneratorAlgorithm\" option to \"reference\" to improve the performance.",
                time_spent.as_secs_f64() * 1000.0
            ));
        }
        sha256_hex(&opaque_token_string)
    }

    pub fn get_stringified_opaque_token(&self, opaque_token: Option<&OpaqueTokenValue>) -> String {
        opaque_token.map_or_else(String::new, OpaqueTokenValue::stringify)
    }

    pub fn get_module_id(&mut self, metatype: &ModuleId) -> String {
        if let Some(module_id) = self.module_ids_cache.get(metatype) {
            return module_id.clone();
        }
        let module_id = generate_random_string();
        self.module_ids_cache
            .insert(metatype.clone(), module_id.clone());
        module_id
    }

    pub fn get_module_name(&self, metatype: &ModuleId) -> String {
        metatype.as_str().to_owned()
    }

    pub fn last_serialization_warning(&self) -> Option<&str> {
        self.last_serialization_warning.as_deref()
    }
}

impl ModuleOpaqueKeyFactory for DeepHashedModuleOpaqueKeyFactory {
    fn create_for_static(&mut self, module_cls: &ModuleId, _original_ref: Option<&str>) -> String {
        DeepHashedModuleOpaqueKeyFactory::create_for_static(self, module_cls)
    }

    fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
        _original_ref: &str,
    ) -> String {
        DeepHashedModuleOpaqueKeyFactory::create_for_dynamic(self, module_cls, dynamic_metadata)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LazyModuleLoaderLoadOptions {
    pub logger: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LazyModuleDefinition {
    target: ModuleMetadata,
    imports: Vec<ModuleMetadata>,
}

impl LazyModuleDefinition {
    pub fn new(target: ModuleMetadata) -> Self {
        Self {
            target,
            imports: Vec::new(),
        }
    }

    pub fn with_import_metadata(mut self, module: ModuleMetadata) -> Self {
        if !self.target.imports.contains(&module.id) {
            self.target.imports.push(module.id.clone());
        }
        self.imports.push(module);
        self
    }

    fn modules(self) -> Vec<ModuleMetadata> {
        let mut modules = vec![self.target];
        modules.extend(self.imports);
        modules
    }
}

impl From<ModuleMetadata> for LazyModuleDefinition {
    fn from(value: ModuleMetadata) -> Self {
        Self::new(value)
    }
}

impl From<DynamicModuleMetadata> for LazyModuleDefinition {
    fn from(value: DynamicModuleMetadata) -> Self {
        Self::new(value.module)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LazyModuleLoadResult<'a> {
    pub module_ref: ModuleRef<'a>,
    pub target_module: ModuleId,
    pub loaded: bool,
    pub registered_modules: Vec<ModuleId>,
    pub logger_enabled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LazyModuleLoader {
    logger_enabled: bool,
}

impl LazyModuleLoader {
    pub fn new() -> Self {
        Self {
            logger_enabled: true,
        }
    }

    pub fn logger_enabled(&self) -> bool {
        self.logger_enabled
    }

    pub fn load<'a>(
        &mut self,
        container: &'a mut NestContainer,
        loader_fn: impl FnOnce() -> LazyModuleDefinition,
        load_opts: Option<LazyModuleLoaderLoadOptions>,
    ) -> LazyModuleLoadResult<'a> {
        self.register_logger_configuration(load_opts);

        let definition = loader_fn();
        let target_module = definition.target.id.clone();

        if container.modules().get(&target_module).is_some() {
            return LazyModuleLoadResult {
                module_ref: ModuleRef::for_module(container, target_module.clone()),
                target_module,
                loaded: false,
                registered_modules: Vec::new(),
                logger_enabled: self.logger_enabled,
            };
        }

        let mut registered_modules = Vec::new();
        let lazy_modules = self.create_lazy_modules_container(definition.modules());
        for module in lazy_modules {
            if container.modules().get(&module.id).is_none() {
                registered_modules.push(module.id.clone());
                container.register_module(module);
            }
        }
        InstanceLoader.load(container);

        LazyModuleLoadResult {
            module_ref: ModuleRef::for_module(container, target_module.clone()),
            target_module,
            loaded: true,
            registered_modules,
            logger_enabled: self.logger_enabled,
        }
    }

    fn register_logger_configuration(&mut self, load_opts: Option<LazyModuleLoaderLoadOptions>) {
        if load_opts.and_then(|opts| opts.logger) == Some(false) {
            self.logger_enabled = false;
        }
    }

    fn create_lazy_modules_container(
        &self,
        module_instances: Vec<ModuleMetadata>,
    ) -> Vec<ModuleMetadata> {
        let mut seen = HashSet::new();
        module_instances
            .into_iter()
            .filter(|module| seen.insert(module.id.clone()))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InternalProvidersStorage<T = String> {
    http_adapter_host: HttpAdapterHost<T>,
    http_adapter: Option<T>,
}

impl<T> Default for InternalProvidersStorage<T> {
    fn default() -> Self {
        Self {
            http_adapter_host: HttpAdapterHost::new(),
            http_adapter: None,
        }
    }
}

impl<T> InternalProvidersStorage<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn http_adapter_host(&self) -> &HttpAdapterHost<T> {
        &self.http_adapter_host
    }

    pub fn http_adapter(&self) -> Option<&T> {
        self.http_adapter.as_ref()
    }
}

impl<T: Clone> InternalProvidersStorage<T> {
    pub fn set_http_adapter(&mut self, http_adapter: T) {
        self.http_adapter = Some(http_adapter.clone());
        self.http_adapter_host.set_http_adapter(http_adapter);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardRef<T> {
    inner: T,
}

impl<T> ForwardRef<T> {
    pub fn new(inner: T) -> Self {
        Self { inner }
    }

    pub fn resolve(self) -> T {
        self.inner
    }

    pub fn get(&self) -> &T {
        &self.inner
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode<T> {
    value: T,
    parent: Option<usize>,
    children: Vec<usize>,
}

impl<T> TreeNode<T> {
    pub fn new(value: T, parent: Option<usize>) -> Self {
        Self {
            value,
            parent,
            children: Vec::new(),
        }
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn parent(&self) -> Option<usize> {
        self.parent
    }

    pub fn children(&self) -> &[usize] {
        &self.children
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopologyTree {
    nodes: Vec<TreeNode<ModuleId>>,
    links: HashMap<ModuleId, usize>,
}

impl TopologyTree {
    pub fn new(root: ModuleId, modules: &ModulesContainer) -> Self {
        let mut tree = Self {
            nodes: vec![TreeNode::new(root.clone(), None)],
            links: HashMap::from([(root, 0)]),
        };
        tree.traverse_and_map_to_tree(0, modules, 1);
        tree
    }

    pub fn walk(&self, mut callback: impl FnMut(&ModuleId, usize)) {
        self.walk_node(0, 1, &mut callback);
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn walk_node(
        &self,
        node_index: usize,
        depth: usize,
        callback: &mut impl FnMut(&ModuleId, usize),
    ) {
        let node = &self.nodes[node_index];
        callback(node.value(), depth);
        for child in node.children() {
            self.walk_node(*child, depth + 1, callback);
        }
    }

    fn traverse_and_map_to_tree(
        &mut self,
        node_index: usize,
        modules: &ModulesContainer,
        depth: i32,
    ) {
        let Some(module) = modules.get(self.nodes[node_index].value()) else {
            return;
        };

        for child in &module.imports {
            if let Some(existing_index) = self.links.get(child).copied() {
                if self.has_cycle_with(node_index, child) {
                    continue;
                }
                let existing_depth = self.get_depth(existing_index);
                if existing_depth >= 0 && existing_depth < depth {
                    self.relink(existing_index, node_index);
                }
                continue;
            }

            let child_index = self.nodes.len();
            self.nodes
                .push(TreeNode::new(child.clone(), Some(node_index)));
            self.nodes[node_index].children.push(child_index);
            self.links.insert(child.clone(), child_index);
            self.traverse_and_map_to_tree(child_index, modules, depth + 1);
        }
    }

    fn relink(&mut self, node_index: usize, parent_index: usize) {
        if let Some(old_parent) = self.nodes[node_index].parent {
            self.nodes[old_parent]
                .children
                .retain(|child| *child != node_index);
        }
        self.nodes[node_index].parent = Some(parent_index);
        if !self.nodes[parent_index].children.contains(&node_index) {
            self.nodes[parent_index].children.push(node_index);
        }
    }

    fn get_depth(&self, node_index: usize) -> i32 {
        let mut visited = HashSet::new();
        let mut depth = 0;
        let mut current = Some(node_index);

        while let Some(index) = current {
            if !visited.insert(index) {
                return -1;
            }
            depth += 1;
            current = self.nodes[index].parent;
        }

        depth
    }

    fn has_cycle_with(&self, node_index: usize, target: &ModuleId) -> bool {
        let mut visited = HashSet::new();
        let mut current = Some(node_index);

        while let Some(index) = current {
            if self.nodes[index].value() == target {
                return true;
            }
            if !visited.insert(index) {
                return false;
            }
            current = self.nodes[index].parent;
        }

        false
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CircularDependencyDiagnostic {
    pub chain: Vec<InjectionToken>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectorError {
    ProviderNotFound(InjectionToken),
    UnknownElement(String),
    InvalidClassScope(InjectionToken),
    CircularDependency(CircularDependencyDiagnostic),
}

fn detect_cycle(
    container: &NestContainer,
    token: &InjectionToken,
    stack: &mut Vec<InjectionToken>,
) -> Result<(), InjectorError> {
    if let Some(position) = stack.iter().position(|item| item == token) {
        let mut chain = stack[position..].to_vec();
        chain.push(token.clone());
        return Err(InjectorError::CircularDependency(
            CircularDependencyDiagnostic { chain },
        ));
    }

    let Some(wrapper) = container.get_provider(token) else {
        return Ok(());
    };

    stack.push(token.clone());
    for dependency in wrapper.dependencies() {
        detect_cycle(container, dependency, stack)?;
    }
    stack.pop();
    Ok(())
}

fn pluck_static_instance(
    token: &InjectionToken,
    link: InstanceLink,
) -> Result<InstanceWrapper, InjectorError> {
    if link.wrapper_ref.scope() == ProviderScope::Request
        || link.wrapper_ref.is_transient()
        || !link.wrapper_ref.is_dependency_tree_static()
    {
        return Err(InjectorError::InvalidClassScope(token.clone()));
    }

    Ok(link.wrapper_ref)
}

fn next_application_id() -> String {
    let counter = APPLICATION_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("application-{counter:021}")
}

fn module_ids_value(module_ids: &[ModuleId]) -> OpaqueTokenValue {
    OpaqueTokenValue::Array(
        module_ids
            .iter()
            .map(|module_id| OpaqueTokenValue::String(module_id.as_str().to_owned()))
            .collect(),
    )
}

fn generate_random_string() -> String {
    let counter = MODULE_OPAQUE_RANDOM_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!("{nanos:x}{counter:x}")
}

fn sha256_hex(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}

fn json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => escaped.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => escaped.push(ch),
        }
    }
    escaped.push('"');
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::interfaces::{
        ClassProvider, ExistingProvider, FactoryProvider, ProviderDefinition, Scope, ValueProvider,
    };
    use crate::core::metadata::{
        ControllerMetadata, DependencyMetadata, ProviderFactoryKind, ProviderMetadata,
    };

    struct AppModule;
    struct CatsService;
    struct ConfigService;

    #[test]
    fn container_registers_modules_and_provider_wrappers() {
        let cats = InjectionToken::of::<CatsService>();
        let config = InjectionToken::of::<ConfigService>();
        let module = ModuleMetadata::new(ModuleId::of::<AppModule>()).with_provider(
            ProviderMetadata::new(cats.clone())
                .with_dependency(DependencyMetadata::required(config.clone())),
        );

        let mut container = NestContainer::new();
        container.register_module(module);
        container.register_value(config);

        let wrapper = Injector.lookup(&container, &cats).unwrap();
        assert!(!wrapper.is_resolved());
        assert_eq!(
            wrapper.dependencies(),
            &[InjectionToken::of::<ConfigService>()]
        );
    }

    #[test]
    fn instance_loader_resolves_wrappers_and_module_ref_reads_them() {
        let cats = InjectionToken::of::<CatsService>();
        let module = ModuleMetadata::new(ModuleId::of::<AppModule>())
            .with_provider(ProviderMetadata::new(cats.clone()));

        let mut container = NestContainer::new();
        container.register_module(module);

        assert!(!container.get_provider(&cats).unwrap().is_resolved());

        let report = InstanceLoader.load(&mut container);
        let module_ref = container.module_ref();

        assert_eq!(report.resolved, vec![cats.clone()]);
        assert!(module_ref.has(&cats));
        assert!(module_ref.get(&cats).unwrap().is_resolved());
    }

    #[test]
    fn modules_container_tracks_application_id_lookup_and_rpc_targets() {
        let mut first = ModulesContainer::default();
        let second = ModulesContainer::default();
        let module = ModuleMetadata::new(ModuleId::named("App"));

        first.add_module(module.clone());
        first.add_rpc_target("CatsRpcController");

        assert_ne!(first.application_id(), second.application_id());
        assert_eq!(first.get_by_id("App"), Some(&module));
        assert_eq!(first.rpc_targets(), &["CatsRpcController".to_owned()]);
    }

    #[test]
    fn module_ref_find_matches_static_lookup_scope_rules_and_introspection() {
        let singleton = InjectionToken::named("Singleton");
        let request = InjectionToken::named("RequestScoped");
        let transient = InjectionToken::named("TransientScoped");
        let dynamic = InjectionToken::named("DynamicTree");
        let first = ModuleId::named("First");
        let second = ModuleId::named("Second");

        let mut container = NestContainer::new();
        container.register_module(
            ModuleMetadata::new(first.clone())
                .with_provider(ProviderMetadata::new(singleton.clone()))
                .with_provider(
                    ProviderMetadata::new(request.clone()).with_scope(ProviderScope::Request),
                ),
        );
        container.register_module(
            ModuleMetadata::new(second.clone())
                .with_provider(ProviderMetadata::new(singleton.clone()))
                .with_provider(
                    ProviderMetadata::new(transient.clone()).with_scope(ProviderScope::Transient),
                )
                .with_provider(ProviderMetadata::new(dynamic.clone())),
        );
        container
            .get_provider_mut(&dynamic)
            .unwrap()
            .dependency_tree_static = false;
        assert_eq!(
            container.get_provider(&request).unwrap().scope(),
            ProviderScope::Request
        );

        let module_ref = ModuleRef::for_module(&container, first.clone());

        assert_eq!(
            module_ref.find(&singleton, ModuleRefGetOrResolveOptions::default()),
            Ok(ModuleRefLookup::One(InstanceWrapper::pending(
                singleton.clone()
            )))
        );
        assert!(matches!(
            module_ref.find(
                &singleton,
                ModuleRefGetOrResolveOptions {
                    module_id: None,
                    each: true
                }
            ),
            Ok(ModuleRefLookup::Many(items)) if items.len() == 2
        ));
        assert_eq!(
            module_ref.introspect(&request),
            Ok(IntrospectionResult {
                scope: ProviderScope::Request
            })
        );
        assert_eq!(
            module_ref.introspect(&transient),
            Ok(IntrospectionResult {
                scope: ProviderScope::Transient
            })
        );
        assert!(matches!(
            module_ref.find(
                &request,
                ModuleRefGetOrResolveOptions {
                    module_id: Some(&first),
                    each: false
                }
            ),
            Err(InjectorError::InvalidClassScope(token)) if token == request
        ));
        assert!(matches!(
            ModuleRef::for_module(&container, second).find(
                &dynamic,
                ModuleRefGetOrResolveOptions::default()
            ),
            Err(InjectorError::InvalidClassScope(token)) if token == dynamic
        ));
    }

    #[test]
    fn instance_links_host_maps_provider_tokens_to_modules() {
        let cats = InjectionToken::of::<CatsService>();
        let module = ModuleMetadata::new(ModuleId::of::<AppModule>())
            .with_provider(ProviderMetadata::new(cats.clone()));
        let mut container = NestContainer::new();
        container.register_module(module);

        let links = InstanceLinksHost::from_container(&container);

        assert_eq!(links.module_for(&cats), Some(&ModuleId::of::<AppModule>()));
    }

    #[test]
    fn instance_links_host_returns_last_link_each_link_and_module_scoped_link() {
        let shared = InjectionToken::named("SharedService");
        let controller = InjectionToken::named("CatsController");
        let mut container = NestContainer::new();
        container.register_module(
            ModuleMetadata::new(ModuleId::named("First"))
                .with_provider(ProviderMetadata::new(shared.clone()))
                .with_controller(ControllerMetadata::new(controller.clone(), "/cats")),
        );
        container.register_module(
            ModuleMetadata::new(ModuleId::named("Second"))
                .with_provider(ProviderMetadata::new(shared.clone())),
        );

        let links = InstanceLinksHost::from_container(&container);

        assert_eq!(
            links.get(&shared).unwrap().module_id,
            ModuleId::named("Second")
        );
        assert_eq!(
            links
                .get_with_options(
                    &shared,
                    InstanceLinksGetOptions {
                        module_id: Some(&ModuleId::named("First")),
                        each: false,
                    },
                )
                .unwrap(),
            InstanceLinksLookup::One(InstanceLink {
                token: shared.clone(),
                wrapper_ref: InstanceWrapper::pending(shared.clone()),
                collection: HostCollection::Providers,
                module_id: ModuleId::named("First"),
            })
        );
        assert!(matches!(
            links
                .get_with_options(
                    &shared,
                    InstanceLinksGetOptions {
                        module_id: None,
                        each: true,
                    },
                )
                .unwrap(),
            InstanceLinksLookup::Many(items) if items.len() == 2
        ));
        assert_eq!(
            links.get(&controller).unwrap().collection,
            HostCollection::Controllers
        );
        assert_eq!(
            links.get(&InjectionToken::named("Missing")).unwrap_err(),
            InjectorError::UnknownElement("Missing".to_owned())
        );
    }

    #[test]
    fn injector_reports_circular_dependencies() {
        let a = InjectionToken::named("A");
        let b = InjectionToken::named("B");
        let module = ModuleMetadata::new(ModuleId::named("App"))
            .with_provider(
                ProviderMetadata::new(a.clone())
                    .with_dependency(DependencyMetadata::required(b.clone())),
            )
            .with_provider(
                ProviderMetadata::new(b.clone())
                    .with_dependency(DependencyMetadata::required(a.clone())),
            );

        let mut container = NestContainer::new();
        container.register_module(module);

        let err = Injector
            .assert_no_circular_dependencies(&container)
            .unwrap_err();
        assert!(matches!(err, InjectorError::CircularDependency(_)));
    }

    #[test]
    fn dynamic_module_builder_marks_global_and_exports() {
        let token = InjectionToken::named("CONFIG");
        let dynamic = DynamicModuleBuilder::new(ModuleMetadata::new(ModuleId::named("Config")))
            .global()
            .export(token.clone())
            .build();

        assert!(dynamic.module.global);
        assert_eq!(dynamic.module.exports, vec![token]);
    }

    #[test]
    fn by_reference_opaque_key_factory_caches_keys_on_original_reference() {
        let module = ModuleId::named("CatsModule");
        let metadata = DynamicModuleOpaqueMetadata::new(OpaqueTokenValue::object([(
            "providers",
            OpaqueTokenValue::Array(vec![OpaqueTokenValue::String("CatsService".to_owned())]),
        )]));
        let mut random_factory = ByReferenceModuleOpaqueKeyFactory::new();
        let mut shallow_factory = ByReferenceModuleOpaqueKeyFactory::shallow();

        let static_token = random_factory.create_for_static(&module, None);
        assert_eq!(
            static_token,
            random_factory.create_for_static(&module, None)
        );

        let dynamic_token =
            shallow_factory.create_for_dynamic(&module, &metadata, "dynamic-module-ref");
        assert_eq!(
            dynamic_token,
            shallow_factory.create_for_dynamic(&module, &metadata, "dynamic-module-ref")
        );
        assert!(dynamic_token.contains(':'));
        assert_eq!(dynamic_token.rsplit_once(':').unwrap().1.len(), 64);
    }

    #[test]
    fn deep_hashed_opaque_key_factory_hashes_static_and_safe_stringified_dynamic_metadata() {
        let module = ModuleId::named("CatsModule");
        let metadata = DynamicModuleOpaqueMetadata::new(OpaqueTokenValue::object([
            (
                "providers",
                OpaqueTokenValue::Array(vec![
                    OpaqueTokenValue::Class("CatsService".to_owned()),
                    OpaqueTokenValue::Function("function Provider() {}".to_owned()),
                ]),
            ),
            (
                "exports",
                OpaqueTokenValue::Array(vec![OpaqueTokenValue::Symbol("cats".to_owned())]),
            ),
        ]));
        let mut factory = DeepHashedModuleOpaqueKeyFactory::new();

        let static_token = factory.create_for_static(&module);
        assert_eq!(static_token, factory.create_for_static(&module));
        assert_eq!(static_token.len(), 64);
        assert_eq!(
            factory.get_stringified_opaque_token(Some(&metadata.value)),
            "{\"exports\":[\"Symbol(cats)\"],\"providers\":[\"CatsService\",\"function Provider() {}\"]}"
        );

        let dynamic_token = factory.create_for_dynamic(&module, &metadata);
        assert_eq!(
            dynamic_token,
            factory.create_for_dynamic(&module, &metadata)
        );
        assert_eq!(factory.get_stringified_opaque_token(None), "");
    }

    #[test]
    fn provider_classifier_matches_custom_provider_shapes() {
        let token = InjectionToken::named("SERVICE");
        let class = ProviderDefinition::<String>::Class(ClassProvider::new(
            token.clone(),
            InjectionToken::named("ServiceImpl"),
        ));
        let value = ProviderDefinition::Value(ValueProvider::new(token.clone(), None::<String>));
        let factory = ProviderDefinition::<String>::Factory(FactoryProvider::new(token.clone()));
        let token_provider = ProviderDefinition::<String>::Token(token);

        assert!(is_class_provider(&class));
        assert!(is_value_provider(&value));
        assert!(is_factory_provider(&factory));
        assert!(!is_class_provider(&token_provider));
        assert!(!is_value_provider(&token_provider));
        assert!(!is_factory_provider(&token_provider));
    }

    #[test]
    fn silent_logger_accepts_all_logger_calls_without_records() {
        let logger = SilentLogger;

        logger.log("created", &["Application"]);
        logger.error("failed", &["stack", "Application"]);
        logger.warn("warn", &[]);
        logger.debug("debug", &[]);
        logger.verbose("verbose", &[]);
        logger.fatal("fatal", &[]);
        logger.set_log_levels(vec![LogLevel::Error]);
    }

    #[test]
    fn transient_helpers_split_static_transient_and_non_transient_wrappers() {
        let singleton = InstanceWrapper::resolved(InjectionToken::named("Singleton"));
        let transient_host = InstanceWrapper::pending(InjectionToken::named("TransientHost"))
            .with_scope(ProviderScope::Transient)
            .with_static_transient_instance(InstanceWrapper::resolved(InjectionToken::named(
                "TransientInstance",
            )));
        let dynamic = InstanceWrapper::resolved(InjectionToken::named("Dynamic"))
            .with_dependency_tree_static(false);
        let instances = vec![
            (InjectionToken::named("Singleton"), singleton.clone()),
            (InjectionToken::named("TransientHost"), transient_host),
            (InjectionToken::named("Dynamic"), dynamic),
        ];

        let transient_instances = get_transient_instances(&instances);
        let non_transient_instances = get_non_transient_instances(&instances);

        assert_eq!(
            transient_instances[0].token,
            Some(InjectionToken::named("TransientInstance"))
        );
        assert_eq!(non_transient_instances, vec![singleton]);
    }

    #[test]
    fn inquirer_provider_is_transient_factory_under_inquirer_token() {
        let provider = inquirer_provider();

        assert_eq!(provider.token, InjectionToken::named(INQUIRER));
        assert_eq!(provider.scope, ProviderScope::Transient);
        assert_eq!(provider.factory_kind, ProviderFactoryKind::Factory);
    }

    #[test]
    fn injector_constants_match_upstream_static_context_shape() {
        assert_eq!(CONTROLLER_ID_KEY, "CONTROLLER_ID");
        assert_eq!(STATIC_CONTEXT, ContextId { id: 1 });
    }

    #[test]
    fn request_provider_is_request_scoped_noop_factory_metadata() {
        let provider = request_provider();

        assert_eq!(provider.token, InjectionToken::named(REQUEST));
        assert_eq!(provider.scope, ProviderScope::Request);
        assert_eq!(provider.factory_kind, ProviderFactoryKind::Factory);
    }

    #[test]
    fn internal_core_module_registers_base_and_dynamic_providers_with_exports() {
        InitializeOnPreviewAllowlist::clear();
        let custom = ProviderDefinition::<String>::Existing(ExistingProvider::new(
            InjectionToken::named("Alias"),
            InjectionToken::named("Target"),
        ));
        let dynamic = InternalCoreModule::register(&[custom]);

        assert!(dynamic.module.global);
        assert!(
            dynamic
                .module
                .providers
                .iter()
                .any(|provider| provider.token == InjectionToken::named(REQUEST)
                    && provider.scope == ProviderScope::Request)
        );
        assert!(
            dynamic
                .module
                .providers
                .iter()
                .any(|provider| provider.token == InjectionToken::named("Alias")
                    && provider.factory_kind == ProviderFactoryKind::Existing)
        );
        assert!(
            dynamic
                .module
                .exports
                .contains(&InjectionToken::named("Alias"))
        );

        let container = NestContainer::new();
        let host = HttpAdapterHost::<String>::new();
        let factory_module = InternalCoreModuleFactory::create(&container, &host, None);
        assert!(
            factory_module
                .module
                .providers
                .iter()
                .any(|provider| provider.token == InjectionToken::named(LAZY_MODULE_LOADER))
        );
        assert!(InitializeOnPreviewAllowlist::has(&InjectionToken::of::<
            InternalCoreModule,
        >()));
    }

    #[test]
    fn provider_definition_to_metadata_preserves_provider_kinds_scopes_and_injections() {
        let token = InjectionToken::named("Service");
        let dependency = InjectionToken::named("Dependency");

        let class = provider_definition_to_metadata(&ProviderDefinition::<String>::Class(
            ClassProvider::new(token.clone(), dependency.clone()).with_scope(Scope::Request),
        ));
        let factory = provider_definition_to_metadata(&ProviderDefinition::<String>::Factory(
            FactoryProvider::new(token.clone())
                .with_inject(dependency.clone())
                .with_scope(Scope::Transient),
        ));
        let existing = provider_definition_to_metadata(&ProviderDefinition::<String>::Existing(
            ExistingProvider::new(token.clone(), dependency.clone()),
        ));

        assert_eq!(class.scope, ProviderScope::Request);
        assert_eq!(class.dependencies[0].token, dependency);
        assert_eq!(factory.scope, ProviderScope::Transient);
        assert_eq!(factory.factory_kind, ProviderFactoryKind::Factory);
        assert_eq!(existing.factory_kind, ProviderFactoryKind::Existing);
    }

    #[test]
    fn lazy_module_loader_registers_new_modules_resolves_instances_and_reuses_existing_module_ref()
    {
        let mut container = NestContainer::new();
        let mut lazy_loader = LazyModuleLoader::new();
        let provider = InjectionToken::named("B");

        let result = lazy_loader.load(
            &mut container,
            || {
                LazyModuleDefinition::new(
                    ModuleMetadata::new(ModuleId::named("ModuleA"))
                        .with_import(ModuleId::named("ModuleB")),
                )
                .with_import_metadata(
                    ModuleMetadata::new(ModuleId::named("ModuleB"))
                        .with_provider(ProviderMetadata::new(provider.clone())),
                )
            },
            Some(LazyModuleLoaderLoadOptions {
                logger: Some(false),
            }),
        );

        assert!(result.loaded);
        assert_eq!(
            result.module_ref.module_id(),
            Some(&ModuleId::named("ModuleA"))
        );
        assert!(result.module_ref.get(&provider).unwrap().is_resolved());
        assert!(!result.logger_enabled);
        drop(result);

        let second = lazy_loader.load(
            &mut container,
            || LazyModuleDefinition::new(ModuleMetadata::new(ModuleId::named("ModuleA"))),
            None,
        );

        assert!(!second.loaded);
        assert_eq!(
            second.module_ref.module_id(),
            Some(&ModuleId::named("ModuleA"))
        );
    }

    #[test]
    fn internal_providers_storage_keeps_adapter_and_adapter_host_in_sync() {
        let mut storage = InternalProvidersStorage::new();

        assert_eq!(storage.http_adapter(), None);
        assert!(!storage.http_adapter_host().init_emitted());

        storage.set_http_adapter("axum");

        assert_eq!(storage.http_adapter(), Some(&"axum"));
        assert_eq!(storage.http_adapter_host().http_adapter(), Some(&"axum"));
        assert!(storage.http_adapter_host().init_emitted());
    }

    #[test]
    fn settlement_signal_tracks_unsettled_cycles_and_completion() {
        let mut signal = SettlementSignal::new();

        signal.insert_ref("cats-service");

        assert!(signal.is_cycle("cats-service"));
        assert_eq!(signal.as_result(), None);

        signal.complete();

        assert!(!signal.is_cycle("cats-service"));
        assert_eq!(signal.as_result(), Some(Ok(())));
    }

    #[test]
    fn settlement_signal_records_error_settlement() {
        let mut signal = SettlementSignal::new();

        signal.error("boom");

        assert_eq!(signal.as_result(), Some(Err("boom")));
    }

    #[test]
    fn topology_tree_walks_import_graph_and_skips_cycles() {
        let app = ModuleId::named("App");
        let cats = ModuleId::named("Cats");
        let common = ModuleId::named("Common");
        let mut modules = ModulesContainer::default();
        modules.add_module(ModuleMetadata::new(app.clone()).with_import(cats.clone()));
        modules.add_module(ModuleMetadata::new(cats.clone()).with_import(common.clone()));
        modules.add_module(ModuleMetadata::new(common.clone()).with_import(app.clone()));

        let tree = TopologyTree::new(app, &modules);
        let mut walked = Vec::new();
        tree.walk(|module, depth| walked.push((module.as_str().to_owned(), depth)));

        assert_eq!(
            walked,
            vec![
                ("App".to_owned(), 1),
                ("Cats".to_owned(), 2),
                ("Common".to_owned(), 3),
            ]
        );
    }

    #[test]
    fn topology_tree_relinks_existing_subtree_to_deeper_parent() {
        let app = ModuleId::named("App");
        let left = ModuleId::named("Left");
        let right = ModuleId::named("Right");
        let shared = ModuleId::named("Shared");
        let mut modules = ModulesContainer::default();
        modules.add_module(
            ModuleMetadata::new(app.clone())
                .with_import(shared.clone())
                .with_import(left.clone()),
        );
        modules.add_module(ModuleMetadata::new(left.clone()).with_import(right.clone()));
        modules.add_module(ModuleMetadata::new(right.clone()).with_import(shared.clone()));
        modules.add_module(ModuleMetadata::new(shared.clone()));

        let tree = TopologyTree::new(app, &modules);
        let mut walked = Vec::new();
        tree.walk(|module, depth| walked.push((module.as_str().to_owned(), depth)));

        assert_eq!(
            walked,
            vec![
                ("App".to_owned(), 1),
                ("Left".to_owned(), 2),
                ("Right".to_owned(), 3),
                ("Shared".to_owned(), 4),
            ]
        );
    }
}
