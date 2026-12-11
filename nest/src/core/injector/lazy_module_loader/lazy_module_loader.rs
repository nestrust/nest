//! Source: nestjs-upstream/packages/core/injector/lazy-module-loader/lazy-module-loader.ts.

use std::collections::HashSet;

use crate::core::metadata::{ModuleId, ModuleMetadata};

use super::super::{DynamicModuleMetadata, InstanceLoader, ModuleRef, NestContainer};
use super::LazyModuleLoaderLoadOptions;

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
