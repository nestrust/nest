//! Port path for upstream `packages/testing/testing-module.ts`.

use std::any::Any;
use std::sync::Arc;

use crate::core::{
    ApplicationConfig, ModuleId, NestInMemoryModuleRef, NestModuleId, NestModuleMetadata,
    NestModuleRef, NestProviderDescriptor, NestProviderToken, injector::NestContainer,
};

use super::testing_module_builder::TestingModuleOptions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestingModule {
    container: NestContainer,
    root_module: ModuleId,
    application_config: ApplicationConfig,
    options: TestingModuleOptions,
    testing_logger_applied: bool,
}

impl TestingModule {
    pub(crate) fn new(
        container: NestContainer,
        root_module: ModuleId,
        options: TestingModuleOptions,
        testing_logger_applied: bool,
    ) -> Self {
        Self {
            container,
            root_module,
            application_config: ApplicationConfig::default(),
            options,
            testing_logger_applied,
        }
    }

    pub fn container(&self) -> &NestContainer {
        &self.container
    }

    pub fn root_module(&self) -> &ModuleId {
        &self.root_module
    }

    pub fn application_config(&self) -> &ApplicationConfig {
        &self.application_config
    }

    pub fn options(&self) -> &TestingModuleOptions {
        &self.options
    }

    pub fn testing_logger_applied(&self) -> bool {
        self.testing_logger_applied
    }

    pub fn create_nest_application(&self) -> TestApplication {
        self.create_nest_application_with_adapter(TestHttpAdapter::default())
    }

    pub fn create_nest_application_with_adapter(
        &self,
        http_adapter: TestHttpAdapter,
    ) -> TestApplication {
        TestApplication {
            container: self.container.clone(),
            application_config: self.application_config.clone(),
            http_adapter,
            initialized: false,
            closed: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestHttpAdapter {
    name: String,
    patch: bool,
}

impl TestHttpAdapter {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            patch: true,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn patch(&self) -> bool {
        self.patch
    }
}

impl Default for TestHttpAdapter {
    fn default() -> Self {
        Self::new("express")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestApplication {
    container: NestContainer,
    application_config: ApplicationConfig,
    http_adapter: TestHttpAdapter,
    initialized: bool,
    closed: bool,
}

impl TestApplication {
    pub fn init(mut self) -> Self {
        self.initialized = true;
        self
    }

    pub fn close(mut self) -> Self {
        self.closed = true;
        self
    }

    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn container(&self) -> &NestContainer {
        &self.container
    }

    pub fn application_config(&self) -> &ApplicationConfig {
        &self.application_config
    }

    pub fn http_adapter(&self) -> &TestHttpAdapter {
        &self.http_adapter
    }

    pub fn patch(&self) -> bool {
        self.http_adapter.patch()
    }
}

pub trait NestTestingModule: NestModuleRef {
    fn metadata(&self) -> &NestModuleMetadata;
}

#[derive(Clone)]
pub struct NestTestingModulePlaceholder {
    module_ref: NestInMemoryModuleRef,
}

impl NestTestingModulePlaceholder {
    pub fn new(metadata: NestModuleMetadata) -> Self {
        Self {
            module_ref: NestInMemoryModuleRef::new(metadata),
        }
    }

    pub fn module_ref(&self) -> &NestInMemoryModuleRef {
        &self.module_ref
    }
}

impl NestModuleRef for NestTestingModulePlaceholder {
    fn module_id(&self) -> &NestModuleId {
        self.module_ref.module_id()
    }

    fn get_by_token(&self, token: &NestProviderToken) -> Option<Arc<dyn Any + Send + Sync>> {
        self.module_ref.get_by_token(token)
    }
}

impl NestTestingModule for NestTestingModulePlaceholder {
    fn metadata(&self) -> &NestModuleMetadata {
        self.module_ref.metadata()
    }
}

#[derive(Default)]
pub struct NestTestingModuleBuilderPlaceholder {
    imports: Vec<NestModuleMetadata>,
    providers: Vec<NestProviderDescriptor>,
}

impl NestTestingModuleBuilderPlaceholder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn import(mut self, module: NestModuleMetadata) -> Self {
        self.imports.push(module);
        self
    }

    pub fn provider(mut self, provider: NestProviderDescriptor) -> Self {
        self.providers.push(provider);
        self
    }

    pub fn compile(self) -> NestTestingModulePlaceholder {
        let metadata = self.providers.into_iter().fold(
            NestModuleMetadata::new("testing", "TestingModule"),
            |metadata, provider| metadata.with_provider(provider),
        );

        let metadata = self.imports.into_iter().fold(metadata, |metadata, module| {
            metadata.with_import(module.id().clone())
        });

        NestTestingModulePlaceholder::new(metadata)
    }
}
