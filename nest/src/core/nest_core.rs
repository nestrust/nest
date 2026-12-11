//! Compatibility contracts for future `@nestjs/core` parity consumers.

use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NestProviderToken {
    type_id: TypeId,
    type_name: &'static str,
}

impl NestProviderToken {
    pub fn of<T: Any>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: type_name::<T>(),
        }
    }

    pub fn type_id(&self) -> TypeId {
        self.type_id
    }

    pub fn type_name(&self) -> &'static str {
        self.type_name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NestProviderScope {
    Singleton,
    Request,
    Transient,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestProviderDescriptor {
    token: NestProviderToken,
    name: Option<String>,
    scope: NestProviderScope,
}

impl NestProviderDescriptor {
    pub fn new(token: NestProviderToken) -> Self {
        Self {
            token,
            name: None,
            scope: NestProviderScope::Singleton,
        }
    }

    pub fn of<T: Any>() -> Self {
        Self::new(NestProviderToken::of::<T>())
    }

    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn scoped(mut self, scope: NestProviderScope) -> Self {
        self.scope = scope;
        self
    }

    pub fn token(&self) -> &NestProviderToken {
        &self.token
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn scope(&self) -> NestProviderScope {
        self.scope
    }
}

pub trait NestProviderWrapper: Send + Sync {
    fn descriptor(&self) -> &NestProviderDescriptor;

    fn is_resolved(&self) -> bool;

    fn instance(&self) -> Option<Arc<dyn Any + Send + Sync>>;
}

#[derive(Clone)]
pub struct NestInstanceWrapper {
    descriptor: NestProviderDescriptor,
    instance: Option<Arc<dyn Any + Send + Sync>>,
}

impl NestInstanceWrapper {
    pub fn unresolved(descriptor: NestProviderDescriptor) -> Self {
        Self {
            descriptor,
            instance: None,
        }
    }

    pub fn from_instance<T>(instance: T) -> Self
    where
        T: Any + Send + Sync,
    {
        Self {
            descriptor: NestProviderDescriptor::of::<T>(),
            instance: Some(Arc::new(instance)),
        }
    }

    pub fn with_descriptor<T>(descriptor: NestProviderDescriptor, instance: T) -> Self
    where
        T: Any + Send + Sync,
    {
        Self {
            descriptor,
            instance: Some(Arc::new(instance)),
        }
    }
}

impl NestProviderWrapper for NestInstanceWrapper {
    fn descriptor(&self) -> &NestProviderDescriptor {
        &self.descriptor
    }

    fn is_resolved(&self) -> bool {
        self.instance.is_some()
    }

    fn instance(&self) -> Option<Arc<dyn Any + Send + Sync>> {
        self.instance.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NestModuleId(String);

impl NestModuleId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestModuleMetadata {
    id: NestModuleId,
    name: String,
    imports: Vec<NestModuleId>,
    exports: Vec<NestProviderToken>,
    providers: Vec<NestProviderDescriptor>,
}

impl NestModuleMetadata {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: NestModuleId::new(id),
            name: name.into(),
            imports: Vec::new(),
            exports: Vec::new(),
            providers: Vec::new(),
        }
    }

    pub fn with_import(mut self, module_id: NestModuleId) -> Self {
        self.imports.push(module_id);
        self
    }

    pub fn with_export(mut self, token: NestProviderToken) -> Self {
        self.exports.push(token);
        self
    }

    pub fn with_provider(mut self, provider: NestProviderDescriptor) -> Self {
        self.providers.push(provider);
        self
    }

    pub fn id(&self) -> &NestModuleId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn imports(&self) -> &[NestModuleId] {
        &self.imports
    }

    pub fn exports(&self) -> &[NestProviderToken] {
        &self.exports
    }

    pub fn providers(&self) -> &[NestProviderDescriptor] {
        &self.providers
    }
}

pub trait NestModuleRef: Send + Sync {
    fn module_id(&self) -> &NestModuleId;

    fn get_by_token(&self, token: &NestProviderToken) -> Option<Arc<dyn Any + Send + Sync>>;

    fn contains_provider(&self, token: &NestProviderToken) -> bool {
        self.get_by_token(token).is_some()
    }

    fn get<T>(&self) -> Option<Arc<T>>
    where
        T: Any + Send + Sync,
    {
        self.get_by_token(&NestProviderToken::of::<T>())
            .and_then(|value| value.downcast::<T>().ok())
    }
}

#[derive(Clone)]
pub struct NestInMemoryModuleRef {
    metadata: NestModuleMetadata,
    providers: HashMap<NestProviderToken, Arc<dyn Any + Send + Sync>>,
}

impl NestInMemoryModuleRef {
    pub fn new(metadata: NestModuleMetadata) -> Self {
        Self {
            metadata,
            providers: HashMap::new(),
        }
    }

    pub fn with_provider<T>(mut self, provider: T) -> Self
    where
        T: Any + Send + Sync,
    {
        self.providers
            .insert(NestProviderToken::of::<T>(), Arc::new(provider));
        self
    }

    pub fn metadata(&self) -> &NestModuleMetadata {
        &self.metadata
    }
}

impl NestModuleRef for NestInMemoryModuleRef {
    fn module_id(&self) -> &NestModuleId {
        self.metadata.id()
    }

    fn get_by_token(&self, token: &NestProviderToken) -> Option<Arc<dyn Any + Send + Sync>> {
        self.providers.get(token).cloned()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NestContextId(u64);

impl NestContextId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn value(&self) -> u64 {
        self.0
    }
}

pub trait NestRequestContextRegistry: Send + Sync {
    fn register_request_by_context_id(
        &mut self,
        request: Arc<dyn Any + Send + Sync>,
        context_id: NestContextId,
    );

    fn get_request_by_context_id(
        &self,
        context_id: NestContextId,
    ) -> Option<Arc<dyn Any + Send + Sync>>;
}

#[derive(Default)]
pub struct NestInMemoryRequestContextRegistry {
    requests: HashMap<NestContextId, Arc<dyn Any + Send + Sync>>,
}

impl NestInMemoryRequestContextRegistry {
    pub fn new() -> Self {
        Self::default()
    }
}

impl NestRequestContextRegistry for NestInMemoryRequestContextRegistry {
    fn register_request_by_context_id(
        &mut self,
        request: Arc<dyn Any + Send + Sync>,
        context_id: NestContextId,
    ) {
        self.requests.insert(context_id, request);
    }

    fn get_request_by_context_id(
        &self,
        context_id: NestContextId,
    ) -> Option<Arc<dyn Any + Send + Sync>> {
        self.requests.get(&context_id).cloned()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestModulesIntrospection {
    pub modules: Vec<NestModuleMetadata>,
    pub providers: Vec<NestProviderDescriptor>,
}

pub trait NestModulesContainer: Send + Sync {
    fn modules(&self) -> Vec<&NestModuleMetadata>;

    fn get_module(&self, id: &NestModuleId) -> Option<&NestModuleMetadata>;

    fn introspect(&self) -> NestModulesIntrospection {
        let modules: Vec<NestModuleMetadata> = self.modules().into_iter().cloned().collect();
        let providers = modules
            .iter()
            .flat_map(|module| module.providers().iter().cloned())
            .collect();

        NestModulesIntrospection { modules, providers }
    }
}

#[derive(Default)]
pub struct NestInMemoryModulesContainer {
    modules: HashMap<NestModuleId, NestModuleMetadata>,
}

impl NestInMemoryModulesContainer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_module(&mut self, metadata: NestModuleMetadata) -> &mut Self {
        self.modules.insert(metadata.id().clone(), metadata);
        self
    }
}

impl NestModulesContainer for NestInMemoryModulesContainer {
    fn modules(&self) -> Vec<&NestModuleMetadata> {
        self.modules.values().collect()
    }

    fn get_module(&self, id: &NestModuleId) -> Option<&NestModuleMetadata> {
        self.modules.get(id)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct Request {
        id: u32,
    }

    #[derive(Debug, PartialEq, Eq)]
    struct Service {
        name: &'static str,
    }

    #[test]
    fn module_ref_resolves_registered_provider_by_type() {
        let module_ref = NestInMemoryModuleRef::new(NestModuleMetadata::new("app", "AppModule"))
            .with_provider(Service { name: "heroes" });

        let service = module_ref.get::<Service>().expect("service should resolve");

        assert_eq!(service.name, "heroes");
        assert_eq!(module_ref.module_id().as_str(), "app");
    }

    #[test]
    fn request_context_registry_round_trips_request_instances() {
        let mut registry = NestInMemoryRequestContextRegistry::new();
        let context_id = NestContextId::new(7);

        registry.register_request_by_context_id(Arc::new(Request { id: 42 }), context_id);
        let request = registry
            .get_request_by_context_id(context_id)
            .expect("request should be present")
            .downcast::<Request>()
            .expect("request type should match");

        assert_eq!(request.id, 42);
    }

    #[test]
    fn modules_container_exposes_module_and_provider_introspection() {
        let provider = NestProviderDescriptor::of::<Service>()
            .named("Service")
            .scoped(NestProviderScope::Request);
        let metadata = NestModuleMetadata::new("heroes", "HeroesModule").with_provider(provider);
        let mut container = NestInMemoryModulesContainer::new();

        container.register_module(metadata);
        let result = container.introspect();

        assert_eq!(result.modules.len(), 1);
        assert_eq!(result.providers.len(), 1);
        assert_eq!(result.providers[0].name(), Some("Service"));
        assert_eq!(result.providers[0].scope(), NestProviderScope::Request);
    }
}
