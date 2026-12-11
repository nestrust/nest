//! Configurable module host interface and type proxies.

use super::configurable_module_cls_interface::ConfigurableModuleClass;
use crate::core::metadata::{InjectionToken, ModuleId};

#[derive(Debug, Clone)]
pub struct ConfigurableModuleHost {
    pub module: ModuleId,
    pub module_name: String,
    pub options_token: InjectionToken,
    pub extras: Vec<String>,
    pub class_method_name: String,
    pub factory_method_name: String,
    pub configurable_module_class: ConfigurableModuleClass,
    pub async_options_type: TypeProxy,
    pub options_type: TypeProxy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeProxy {
    type_name: &'static str,
}

impl TypeProxy {
    pub fn new(type_name: &'static str) -> Self {
        Self { type_name }
    }

    pub fn get(&self) -> Result<(), TypeProxyError> {
        Err(TypeProxyError {
            message: format!(
                "\"{}\" is not supposed to be used as a value.",
                self.type_name
            ),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeProxyError {
    message: String,
}

impl TypeProxyError {
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for TypeProxyError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.message())
    }
}

impl std::error::Error for TypeProxyError {}
