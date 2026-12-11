//! Port path for upstream `packages/testing/testing-module.builder.ts`.

use std::collections::{HashMap, HashSet};

use crate::core::{
    ControllerMetadata, InjectionToken, ModuleId, ModuleMetadata, ProviderFactoryKind,
    ProviderMetadata, injector::NestContainer,
};

use super::interfaces::{
    MockFactory, MockProvider, OverrideEnhancerBuilder, OverrideModuleBuilder,
    OverrideProviderBuilder,
};
use super::services::TestingLogger;
use super::testing_module::TestingModule;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TestingModuleOptions {
    pub snapshot: bool,
    pub preview: bool,
}

impl TestingModuleOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(mut self) -> Self {
        self.snapshot = true;
        self
    }

    pub fn preview(mut self) -> Self {
        self.preview = true;
        self
    }
}

pub struct TestingModuleBuilder {
    pub(crate) metadata: ModuleMetadata,
    pub(crate) provider_overrides: HashMap<InjectionToken, ProviderMetadata>,
    pub(crate) controller_overrides: HashMap<InjectionToken, ControllerMetadata>,
    pub(crate) enhancer_overrides: HashMap<InjectionToken, ProviderMetadata>,
    pub(crate) module_overrides: HashMap<ModuleId, ModuleMetadata>,
    pub(crate) mocker: Option<MockFactory>,
    pub(crate) testing_logger_applied: bool,
    pub(crate) options: TestingModuleOptions,
}

impl TestingModuleBuilder {
    pub fn new(metadata: ModuleMetadata) -> Self {
        Self {
            metadata,
            provider_overrides: HashMap::new(),
            controller_overrides: HashMap::new(),
            enhancer_overrides: HashMap::new(),
            module_overrides: HashMap::new(),
            mocker: None,
            testing_logger_applied: false,
            options: TestingModuleOptions::default(),
        }
    }

    pub fn with_options(mut self, options: TestingModuleOptions) -> Self {
        self.options = options;
        self
    }

    /// Port of upstream `TestingModuleBuilder.setLogger()`.
    pub fn set_logger(mut self, _testing_logger: TestingLogger) -> Self {
        self.testing_logger_applied = true;
        self
    }

    pub fn use_mocker<F>(mut self, mocker: F) -> Self
    where
        F: Fn(&InjectionToken) -> Option<MockProvider> + 'static,
    {
        self.mocker = Some(Box::new(mocker));
        self
    }

    pub fn override_provider(self, token: InjectionToken) -> OverrideProviderBuilder {
        OverrideProviderBuilder::new(self, token)
    }

    /// Port of upstream `TestingModuleBuilder.overridePipe()`.
    pub fn override_pipe(self, token: InjectionToken) -> OverrideEnhancerBuilder {
        OverrideEnhancerBuilder::new(self, token)
    }

    /// Port of upstream `TestingModuleBuilder.overrideFilter()`.
    pub fn override_filter(self, token: InjectionToken) -> OverrideEnhancerBuilder {
        OverrideEnhancerBuilder::new(self, token)
    }

    /// Port of upstream `TestingModuleBuilder.overrideGuard()`.
    pub fn override_guard(self, token: InjectionToken) -> OverrideEnhancerBuilder {
        OverrideEnhancerBuilder::new(self, token)
    }

    /// Port of upstream `TestingModuleBuilder.overrideInterceptor()`.
    pub fn override_interceptor(self, token: InjectionToken) -> OverrideEnhancerBuilder {
        OverrideEnhancerBuilder::new(self, token)
    }

    pub fn override_controller(self, token: InjectionToken) -> OverrideControllerBuilder {
        OverrideControllerBuilder {
            builder: self,
            token,
        }
    }

    pub fn override_module(self, module: ModuleId) -> OverrideModuleBuilder {
        OverrideModuleBuilder::new(self, module)
    }

    pub fn compile(self) -> TestingModule {
        self.compile_with_options(TestingModuleOptions::default())
    }

    /// Port of upstream `TestingModuleBuilder.compile(options)`, where
    /// compile-time `snapshot` and `preview` flags override constructor options.
    pub fn compile_with_options(mut self, options: TestingModuleOptions) -> TestingModule {
        if options.snapshot || options.preview {
            self.options = options;
        }
        self.apply_overrides();
        self.apply_dependency_mocks();

        let root_module = self.metadata.id.clone();
        let mut container = NestContainer::new();
        container.register_module(self.metadata);

        for module in self.module_overrides.into_values() {
            container.register_module(module);
        }

        TestingModule::new(
            container,
            root_module,
            self.options,
            self.testing_logger_applied,
        )
    }

    fn apply_overrides(&mut self) {
        if let Some(module) = self.module_overrides.get(&self.metadata.id) {
            self.metadata = module.clone();
        }

        for provider in &mut self.metadata.providers {
            if let Some(override_metadata) = self.provider_overrides.remove(&provider.token) {
                *provider = override_metadata;
            }
        }

        for provider in self
            .provider_overrides
            .drain()
            .map(|(_, provider)| provider)
        {
            self.metadata.providers.push(provider);
        }

        for controller in &mut self.metadata.controllers {
            if let Some(override_metadata) = self.controller_overrides.remove(&controller.token) {
                *controller = override_metadata;
            }
        }

        for controller in self
            .controller_overrides
            .drain()
            .map(|(_, controller)| controller)
        {
            self.metadata.controllers.push(controller);
        }

        for enhancer in self
            .enhancer_overrides
            .drain()
            .map(|(_, enhancer)| enhancer)
        {
            register_type_dependencies_for_provider(&mut self.metadata.providers, &enhancer);
            upsert_provider_metadata(&mut self.metadata.providers, enhancer);
        }

        for import in &mut self.metadata.imports {
            if let Some(module) = self.module_overrides.get(import) {
                *import = module.id.clone();
            }
        }
    }

    fn apply_dependency_mocks(&mut self) {
        let Some(mocker) = &self.mocker else {
            return;
        };

        let mut known = self
            .metadata
            .providers
            .iter()
            .map(|provider| provider.token.clone())
            .chain(
                self.metadata
                    .controllers
                    .iter()
                    .map(|controller| controller.token.clone()),
            )
            .collect::<HashSet<_>>();

        let dependencies = self
            .metadata
            .providers
            .iter()
            .flat_map(|provider| provider.dependencies.iter())
            .filter_map(|dependency| {
                (!known.contains(&dependency.token)).then_some(&dependency.token)
            })
            .cloned()
            .collect::<Vec<_>>();

        for token in dependencies {
            if let Some(mock) = mocker(&token) {
                let mut metadata = mock.metadata;
                metadata.token = token.clone();
                known.insert(token);
                self.metadata.providers.push(metadata);
            }
        }
    }
}

fn upsert_provider_metadata(providers: &mut Vec<ProviderMetadata>, replacement: ProviderMetadata) {
    if let Some(provider) = providers
        .iter_mut()
        .find(|provider| provider.token == replacement.token)
    {
        *provider = replacement;
    } else {
        providers.push(replacement);
    }
}

fn register_type_dependencies_for_provider(
    providers: &mut Vec<ProviderMetadata>,
    provider: &ProviderMetadata,
) {
    if provider.factory_kind != ProviderFactoryKind::Type {
        return;
    }

    let dependencies = provider
        .dependencies
        .iter()
        .map(|dependency| dependency.token.clone())
        .collect::<Vec<_>>();

    for token in dependencies {
        if providers.iter().any(|provider| provider.token == token) {
            continue;
        }
        providers.push(ProviderMetadata::new(token).with_factory_kind(ProviderFactoryKind::Type));
    }
}

pub struct OverrideControllerBuilder {
    builder: TestingModuleBuilder,
    token: InjectionToken,
}

impl OverrideControllerBuilder {
    pub fn use_class<T>(mut self, base_path: impl Into<String>) -> TestingModuleBuilder
    where
        T: 'static,
    {
        self.builder.controller_overrides.insert(
            self.token,
            ControllerMetadata::new(InjectionToken::of::<T>(), base_path),
        );
        self.builder
    }

    pub fn use_metadata(mut self, metadata: ControllerMetadata) -> TestingModuleBuilder {
        self.builder
            .controller_overrides
            .insert(self.token, metadata);
        self.builder
    }
}
