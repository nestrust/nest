//! Source: nestjs-upstream/packages/testing/interfaces/override-by.interface.ts.

use crate::core::{DependencyMetadata, InjectionToken, ProviderFactoryKind, ProviderMetadata};

use super::super::testing_module_builder::TestingModuleBuilder;
use super::override_by_factory_options_interface::OverrideByFactoryOptions;

pub struct OverrideProviderBuilder {
    pub(crate) builder: TestingModuleBuilder,
    pub(crate) token: InjectionToken,
}

impl OverrideProviderBuilder {
    pub fn new(builder: TestingModuleBuilder, token: InjectionToken) -> Self {
        Self { builder, token }
    }

    pub fn use_value<T>(mut self, _value: T) -> TestingModuleBuilder
    where
        T: 'static,
    {
        self.builder.provider_overrides.insert(
            self.token.clone(),
            ProviderMetadata::new(self.token).with_factory_kind(ProviderFactoryKind::Value),
        );
        self.builder
    }

    pub fn use_factory(self) -> TestingModuleBuilder {
        self.use_factory_options(OverrideByFactoryOptions::new())
    }

    pub fn use_factory_options(
        mut self,
        options: OverrideByFactoryOptions,
    ) -> TestingModuleBuilder {
        let mut metadata = ProviderMetadata::new(self.token.clone())
            .with_factory_kind(ProviderFactoryKind::Factory);
        for token in options.inject {
            metadata = metadata.with_dependency(DependencyMetadata::required(token));
        }
        self.builder.provider_overrides.insert(self.token, metadata);
        self.builder
    }

    pub fn use_class<T>(mut self) -> TestingModuleBuilder
    where
        T: 'static,
    {
        let use_class = InjectionToken::of::<T>();
        self.builder
            .provider_overrides
            .entry(use_class.clone())
            .or_insert_with(|| {
                ProviderMetadata::new(use_class.clone())
                    .with_factory_kind(ProviderFactoryKind::Type)
            });
        self.builder.provider_overrides.insert(
            self.token.clone(),
            ProviderMetadata::new(self.token)
                .with_factory_kind(ProviderFactoryKind::Type)
                .with_dependency(DependencyMetadata::required(use_class)),
        );
        self.builder
    }

    pub fn use_metadata(mut self, metadata: ProviderMetadata) -> TestingModuleBuilder {
        self.builder.provider_overrides.insert(self.token, metadata);
        self.builder
    }
}

pub struct OverrideEnhancerBuilder {
    pub(crate) builder: TestingModuleBuilder,
    pub(crate) token: InjectionToken,
}

impl OverrideEnhancerBuilder {
    pub fn new(builder: TestingModuleBuilder, token: InjectionToken) -> Self {
        Self { builder, token }
    }

    /// Port of upstream `OverrideBy.useValue` for pipe/filter/guard/interceptor overrides.
    pub fn use_value<T>(mut self, _value: T) -> TestingModuleBuilder
    where
        T: 'static,
    {
        self.builder.enhancer_overrides.insert(
            self.token.clone(),
            ProviderMetadata::new(self.token).with_factory_kind(ProviderFactoryKind::Value),
        );
        self.builder
    }

    /// Port of upstream `OverrideBy.useFactory` for pipe/filter/guard/interceptor overrides.
    pub fn use_factory(self) -> TestingModuleBuilder {
        self.use_factory_options(OverrideByFactoryOptions::new())
    }

    pub fn use_factory_options(
        mut self,
        options: OverrideByFactoryOptions,
    ) -> TestingModuleBuilder {
        let mut metadata = ProviderMetadata::new(self.token.clone())
            .with_factory_kind(ProviderFactoryKind::Factory);
        for token in options.inject {
            metadata = metadata.with_dependency(DependencyMetadata::required(token));
        }
        self.builder.enhancer_overrides.insert(self.token, metadata);
        self.builder
    }

    /// Port of upstream `OverrideBy.useClass` for pipe/filter/guard/interceptor overrides.
    pub fn use_class<T>(mut self) -> TestingModuleBuilder
    where
        T: 'static,
    {
        let use_class = InjectionToken::of::<T>();
        self.builder
            .provider_overrides
            .entry(use_class.clone())
            .or_insert_with(|| {
                ProviderMetadata::new(use_class.clone())
                    .with_factory_kind(ProviderFactoryKind::Type)
            });
        self.builder.enhancer_overrides.insert(
            self.token.clone(),
            ProviderMetadata::new(self.token)
                .with_factory_kind(ProviderFactoryKind::Type)
                .with_dependency(DependencyMetadata::required(use_class)),
        );
        self.builder
    }

    pub fn use_metadata(mut self, metadata: ProviderMetadata) -> TestingModuleBuilder {
        self.builder.enhancer_overrides.insert(self.token, metadata);
        self.builder
    }
}
