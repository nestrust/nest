//! Configurable module builder.

use super::constants::{ASYNC_METHOD_SUFFIX, DEFAULT_FACTORY_CLASS_METHOD_KEY, DEFAULT_METHOD_KEY};
use super::interfaces::{
    ConfigurableModuleClass, ConfigurableModuleHost, DynamicModuleDefinition, ModuleOptions,
    TransformModuleDefinition, TypeProxy,
};
use super::utils::{construct_injection_token_string, generate_options_injection_token};
use crate::core::metadata::{InjectionToken, ModuleId};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigurableModuleBuilderOptions {
    pub options_injection_token: Option<InjectionToken>,
    pub module_name: Option<String>,
    pub always_transient: bool,
}

impl ConfigurableModuleBuilderOptions {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Clone)]
pub struct ConfigurableModuleBuilder {
    options: ConfigurableModuleBuilderOptions,
    extras: Option<ModuleOptions>,
    transform_module_definition: TransformModuleDefinition,
    class_method_name: Option<String>,
    factory_method_name: Option<String>,
}

impl std::fmt::Debug for ConfigurableModuleBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfigurableModuleBuilder")
            .field("options", &self.options)
            .field("extras", &self.extras)
            .field("class_method_name", &self.class_method_name)
            .field("factory_method_name", &self.factory_method_name)
            .finish_non_exhaustive()
    }
}

impl Default for ConfigurableModuleBuilder {
    fn default() -> Self {
        Self {
            options: ConfigurableModuleBuilderOptions::default(),
            extras: None,
            transform_module_definition: identity_transform,
            class_method_name: None,
            factory_method_name: None,
        }
    }
}

impl ConfigurableModuleBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_options(options: ConfigurableModuleBuilderOptions) -> Self {
        Self {
            options,
            ..Self::default()
        }
    }

    pub fn set_class_method_name(mut self, name: impl Into<String>) -> Self {
        self.class_method_name = Some(name.into());
        self
    }

    pub fn set_factory_method_name(mut self, name: impl Into<String>) -> Self {
        self.factory_method_name = Some(name.into());
        self
    }

    pub fn set_module_name(mut self, module_name: impl Into<String>) -> Self {
        self.options.module_name = Some(module_name.into());
        self
    }

    pub fn set_options_token(mut self, token: InjectionToken) -> Self {
        self.options.options_injection_token = Some(token);
        self
    }

    pub fn set_always_transient(mut self, always_transient: bool) -> Self {
        self.options.always_transient = always_transient;
        self
    }

    pub fn set_extras(
        mut self,
        extras: ModuleOptions,
        transform_definition: TransformModuleDefinition,
    ) -> Self {
        self.extras = Some(extras);
        self.transform_module_definition = transform_definition;
        self
    }

    pub fn build(mut self) -> ConfigurableModuleHost {
        let class_method_name = self
            .class_method_name
            .unwrap_or_else(|| DEFAULT_METHOD_KEY.to_owned());
        let factory_method_name = self
            .factory_method_name
            .unwrap_or_else(|| DEFAULT_FACTORY_CLASS_METHOD_KEY.to_owned());
        let module_name = self
            .options
            .module_name
            .clone()
            .unwrap_or_else(|| "ConfigurableModule".to_owned());
        let options_token = self
            .options
            .options_injection_token
            .take()
            .unwrap_or_else(|| {
                if self.options.module_name.is_some() {
                    InjectionToken::named(construct_injection_token_string(&module_name))
                } else {
                    generate_options_injection_token()
                }
            });

        let class = ConfigurableModuleClass {
            module: ModuleId::named(module_name.clone()),
            options_token: options_token.clone(),
            extras: self.extras.unwrap_or_default(),
            class_method_name: class_method_name.clone(),
            async_method_name: format!("{class_method_name}{ASYNC_METHOD_SUFFIX}"),
            factory_method_name: factory_method_name.clone(),
            always_transient: self.options.always_transient,
            transform_module_definition: self.transform_module_definition,
        };

        ConfigurableModuleHost {
            module: class.module.clone(),
            module_name,
            options_token,
            extras: class.extras.keys().cloned().collect(),
            class_method_name,
            factory_method_name,
            configurable_module_class: class,
            async_options_type: TypeProxy::new("ASYNC_OPTIONS_TYPE"),
            options_type: TypeProxy::new("OPTIONS_TYPE"),
        }
    }
}

fn identity_transform(
    definition: DynamicModuleDefinition,
    _extra_options: &ModuleOptions,
) -> DynamicModuleDefinition {
    definition
}
