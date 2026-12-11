//! Configurable module class and related provider definitions.

use super::configurable_module_async_options_interface::ConfigurableModuleAsyncOptions;
use crate::common::module_utils::constants::{ASYNC_OPTIONS_METADATA_KEYS, CONFIGURABLE_MODULE_ID};
use crate::common::module_utils::utils::generate_options_injection_token_util::random_string_generator;
use crate::common::module_utils::utils::get_injection_providers;
use crate::core::metadata::{InjectionToken, ModuleId};
use std::collections::BTreeMap;

pub type ModuleOptions = BTreeMap<String, String>;
pub type TransformModuleDefinition =
    fn(DynamicModuleDefinition, &ModuleOptions) -> DynamicModuleDefinition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleUtilsProvider {
    Token(InjectionToken),
    Value {
        provide: InjectionToken,
        use_value: ModuleOptions,
    },
    StringValue {
        provide: InjectionToken,
        use_value: String,
    },
    Factory {
        provide: InjectionToken,
        use_factory: String,
        inject: Vec<InjectionTokenOrOptional>,
    },
    Class {
        provide: InjectionToken,
        use_class: InjectionToken,
    },
}

impl ModuleUtilsProvider {
    pub fn token(&self) -> &InjectionToken {
        match self {
            Self::Token(token) => token,
            Self::Value { provide, .. }
            | Self::StringValue { provide, .. }
            | Self::Factory { provide, .. }
            | Self::Class { provide, .. } => provide,
        }
    }

    pub(crate) fn inject(&self) -> &[InjectionTokenOrOptional] {
        match self {
            Self::Factory { inject, .. } => inject,
            _ => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionalFactoryDependency {
    pub token: InjectionToken,
    pub optional: bool,
}

impl OptionalFactoryDependency {
    pub fn new(token: InjectionToken, optional: bool) -> Self {
        Self { token, optional }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectionTokenOrOptional {
    Token(InjectionToken),
    Optional(OptionalFactoryDependency),
}

impl InjectionTokenOrOptional {
    pub fn token(&self) -> &InjectionToken {
        match self {
            Self::Token(token) => token,
            Self::Optional(dependency) => &dependency.token,
        }
    }
}

impl From<InjectionToken> for InjectionTokenOrOptional {
    fn from(token: InjectionToken) -> Self {
        Self::Token(token)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicModuleDefinition {
    pub module: ModuleId,
    pub imports: Vec<ModuleId>,
    pub providers: Vec<ModuleUtilsProvider>,
    pub global: bool,
}

impl DynamicModuleDefinition {
    pub fn new(module: ModuleId) -> Self {
        Self {
            module,
            imports: Vec::new(),
            providers: Vec::new(),
            global: false,
        }
    }

    pub fn global(mut self) -> Self {
        self.global = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ConfigurableModuleClass {
    pub module: ModuleId,
    pub options_token: InjectionToken,
    pub extras: ModuleOptions,
    pub class_method_name: String,
    pub async_method_name: String,
    pub factory_method_name: String,
    pub always_transient: bool,
    pub transform_module_definition: TransformModuleDefinition,
}

impl ConfigurableModuleClass {
    pub fn register(&self, options: ModuleOptions) -> DynamicModuleDefinition {
        let mut providers = vec![ModuleUtilsProvider::Value {
            provide: self.options_token.clone(),
            use_value: omit_extras(&options, &self.extras),
        }];
        self.push_transient_provider(&mut providers);
        (self.transform_module_definition)(
            DynamicModuleDefinition {
                module: self.module.clone(),
                imports: Vec::new(),
                providers,
                global: false,
            },
            &merge_extras(&self.extras, &options),
        )
    }

    pub fn register_async(
        &self,
        options: ConfigurableModuleAsyncOptions,
    ) -> DynamicModuleDefinition {
        let mut providers = self.create_async_providers(&options);
        self.push_transient_provider(&mut providers);
        (self.transform_module_definition)(
            DynamicModuleDefinition {
                module: self.module.clone(),
                imports: options.imports.clone(),
                providers,
                global: false,
            },
            &merge_extras(&self.extras, &extract_extras_from_async_options(&options)),
        )
    }

    fn push_transient_provider(&self, providers: &mut Vec<ModuleUtilsProvider>) {
        if self.always_transient {
            providers.push(ModuleUtilsProvider::StringValue {
                provide: InjectionToken::named(CONFIGURABLE_MODULE_ID),
                use_value: random_string_generator(),
            });
        }
    }

    fn create_async_providers(
        &self,
        options: &ConfigurableModuleAsyncOptions,
    ) -> Vec<ModuleUtilsProvider> {
        if options.use_existing.is_some() || options.use_factory.is_some() {
            let async_provider = self.create_async_options_provider(options);
            if !options.inject.is_empty() && !options.provide_injection_tokens_from.is_empty() {
                let mut providers = vec![async_provider];
                providers.extend(get_injection_providers(
                    &options.provide_injection_tokens_from,
                    &options.inject,
                ));
                return providers;
            }
            return vec![async_provider];
        }

        vec![
            self.create_async_options_provider(options),
            ModuleUtilsProvider::Class {
                provide: options
                    .use_class
                    .clone()
                    .expect("useClass is required when useFactory/useExisting are absent"),
                use_class: options
                    .use_class
                    .clone()
                    .expect("useClass is required when useFactory/useExisting are absent"),
            },
        ]
    }

    fn create_async_options_provider(
        &self,
        options: &ConfigurableModuleAsyncOptions,
    ) -> ModuleUtilsProvider {
        if let Some(use_factory) = &options.use_factory {
            return ModuleUtilsProvider::Factory {
                provide: self.options_token.clone(),
                use_factory: use_factory.clone(),
                inject: options.inject.clone(),
            };
        }

        ModuleUtilsProvider::Factory {
            provide: self.options_token.clone(),
            use_factory: self.factory_method_name.clone(),
            inject: vec![InjectionTokenOrOptional::Token(
                options
                    .use_existing
                    .clone()
                    .or_else(|| options.use_class.clone())
                    .expect("useExisting or useClass is required for async options"),
            )],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigurableModuleOptionsFactory {
    pub method_name: String,
}

impl ConfigurableModuleOptionsFactory {
    pub fn new(method_name: impl Into<String>) -> Self {
        Self {
            method_name: method_name.into(),
        }
    }
}

fn omit_extras(input: &ModuleOptions, extras: &ModuleOptions) -> ModuleOptions {
    if extras.is_empty() {
        return input.clone();
    }
    input
        .iter()
        .filter(|(key, _)| !extras.contains_key(*key))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn extract_extras_from_async_options(input: &ConfigurableModuleAsyncOptions) -> ModuleOptions {
    input
        .extras
        .iter()
        .filter(|(key, _)| !ASYNC_OPTIONS_METADATA_KEYS.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

pub(crate) fn merge_extras(defaults: &ModuleOptions, overrides: &ModuleOptions) -> ModuleOptions {
    let mut merged = defaults.clone();
    merged.extend(overrides.clone());
    merged
}
