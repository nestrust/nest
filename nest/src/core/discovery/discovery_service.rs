//! Source: nestjs-upstream/packages/core/discovery/discovery-service.ts.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::core::metadata::{
    ControllerMetadata, InjectionToken, MetadataRegistry, ModuleId, ModuleMetadata,
    ProviderMetadata,
};

use super::DiscoverableMetaHostCollection;

static DECORATOR_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscoveryService {
    modules: Vec<ModuleMetadata>,
    providers: Vec<ProviderMetadata>,
    controllers: Vec<ControllerMetadata>,
    discoverable_hosts: DiscoverableMetaHostCollection,
    metadata: HashMap<DiscoverableMetadataTarget, HashMap<String, String>>,
}

impl DiscoveryService {
    pub fn from_registry(registry: &MetadataRegistry) -> Self {
        let modules: Vec<_> = registry.modules().cloned().collect();
        Self::from_modules(modules)
    }

    pub fn from_modules(modules: Vec<ModuleMetadata>) -> Self {
        let providers = modules
            .iter()
            .flat_map(|module| module.providers.iter().cloned())
            .collect();
        let controllers = modules
            .iter()
            .flat_map(|module| module.controllers.iter().cloned())
            .collect();

        Self {
            modules,
            providers,
            controllers,
            discoverable_hosts: DiscoverableMetaHostCollection::default(),
            metadata: HashMap::new(),
        }
    }

    pub fn create_decorator<T>() -> DiscoverableDecorator<T> {
        let id = DECORATOR_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
        DiscoverableDecorator::new(format!("discovery:decorator:{id}"))
    }

    pub fn modules(&self) -> &[ModuleMetadata] {
        &self.modules
    }

    pub fn get_modules(&self, options: DiscoveryOptions) -> Vec<&ModuleMetadata> {
        match options.include {
            Some(include) => self
                .modules
                .iter()
                .filter(|module| include.contains(&module.id))
                .collect(),
            None => self.modules.iter().collect(),
        }
    }

    pub fn providers(&self) -> &[ProviderMetadata] {
        &self.providers
    }

    pub fn get_providers(&self, options: DiscoveryOptions) -> Vec<&ProviderMetadata> {
        if let Some(metadata_key) = options.metadata_key {
            return self
                .discoverable_hosts
                .get_providers_by_meta_key(metadata_key)
                .iter()
                .filter_map(|token| self.provider(token))
                .collect();
        }

        match options.include {
            Some(include) => self
                .modules
                .iter()
                .filter(|module| include.contains(&module.id))
                .flat_map(|module| module.providers.iter())
                .collect(),
            None => self.providers.iter().collect(),
        }
    }

    pub fn controllers(&self) -> &[ControllerMetadata] {
        &self.controllers
    }

    pub fn get_controllers(&self, options: DiscoveryOptions) -> Vec<&ControllerMetadata> {
        if let Some(metadata_key) = options.metadata_key {
            return self
                .discoverable_hosts
                .get_controllers_by_meta_key(metadata_key)
                .iter()
                .filter_map(|token| self.controller(token))
                .collect();
        }

        match options.include {
            Some(include) => self
                .modules
                .iter()
                .filter(|module| include.contains(&module.id))
                .flat_map(|module| module.controllers.iter())
                .collect(),
            None => self.controllers.iter().collect(),
        }
    }

    pub fn provider(&self, token: &InjectionToken) -> Option<&ProviderMetadata> {
        self.providers
            .iter()
            .find(|provider| &provider.token == token)
    }

    pub fn controller(&self, token: &InjectionToken) -> Option<&ControllerMetadata> {
        self.controllers
            .iter()
            .find(|controller| &controller.token == token)
    }

    pub fn discoverable_hosts(&self) -> &DiscoverableMetaHostCollection {
        &self.discoverable_hosts
    }

    pub fn discoverable_hosts_mut(&mut self) -> &mut DiscoverableMetaHostCollection {
        &mut self.discoverable_hosts
    }

    pub fn set_metadata(
        &mut self,
        target: DiscoverableMetadataTarget,
        decorator_key: impl Into<String>,
        value: impl Into<String>,
    ) {
        self.metadata
            .entry(target)
            .or_default()
            .insert(decorator_key.into(), value.into());
    }

    pub fn get_metadata_by_decorator<T>(
        &self,
        decorator: &DiscoverableDecorator<T>,
        token: &InjectionToken,
        method_key: Option<&str>,
    ) -> Option<&str> {
        let target = match method_key {
            Some(method_key) => DiscoverableMetadataTarget::method(token.clone(), method_key),
            None => DiscoverableMetadataTarget::class(token.clone()),
        };
        self.metadata
            .get(&target)
            .and_then(|values| values.get(decorator.key()))
            .map(String::as_str)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscoveryOptions {
    pub include: Option<Vec<ModuleId>>,
    pub metadata_key: Option<String>,
}

impl DiscoveryOptions {
    pub fn include(modules: impl IntoIterator<Item = ModuleId>) -> Self {
        Self {
            include: Some(modules.into_iter().collect()),
            metadata_key: None,
        }
    }

    pub fn metadata_key(metadata_key: impl Into<String>) -> Self {
        Self {
            include: None,
            metadata_key: Some(metadata_key.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoverableDecorator<T> {
    key: String,
    _marker: std::marker::PhantomData<T>,
}

impl<T> DiscoverableDecorator<T> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DiscoverableMetadataTarget {
    Class(InjectionToken),
    Method {
        token: InjectionToken,
        method_key: String,
    },
}

impl DiscoverableMetadataTarget {
    pub fn class(token: InjectionToken) -> Self {
        Self::Class(token)
    }

    pub fn method(token: InjectionToken, method_key: impl Into<String>) -> Self {
        Self::Method {
            token,
            method_key: method_key.into(),
        }
    }
}
