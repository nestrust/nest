//! Module compiler and dependency scanner scaffolds.

use std::collections::{HashMap, HashSet};

use crate::core::{
    injector::NestContainer,
    metadata::{ModuleId, ModuleMetadata},
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleCompiler;

impl ModuleCompiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile(&self, metadata: ModuleMetadata) -> CompiledModule {
        CompiledModule { metadata }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledModule {
    metadata: ModuleMetadata,
}

impl CompiledModule {
    pub fn metadata(&self) -> &ModuleMetadata {
        &self.metadata
    }

    pub fn into_metadata(self) -> ModuleMetadata {
        self.metadata
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DependenciesScanner {
    compiler: ModuleCompiler,
    known_modules: HashMap<ModuleId, ModuleMetadata>,
}

impl DependenciesScanner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_module(mut self, metadata: ModuleMetadata) -> Self {
        self.add_module(metadata);
        self
    }

    pub fn add_module(&mut self, metadata: ModuleMetadata) {
        self.known_modules.insert(metadata.id.clone(), metadata);
    }

    pub fn scan(&self, root_module: ModuleMetadata) -> NestContainer {
        let mut container = NestContainer::new();
        self.scan_into(root_module, &mut container);
        container
    }

    pub fn scan_into(&self, root_module: ModuleMetadata, container: &mut NestContainer) {
        let mut visited = HashSet::new();
        self.register_recursive(root_module, container, &mut visited);
    }

    fn register_recursive(
        &self,
        metadata: ModuleMetadata,
        container: &mut NestContainer,
        visited: &mut HashSet<ModuleId>,
    ) {
        if !visited.insert(metadata.id.clone()) {
            return;
        }

        let imports = metadata.imports.clone();
        let compiled = self.compiler.compile(metadata);
        container.register_module(compiled.into_metadata());

        for import in imports {
            if let Some(imported) = self.known_modules.get(&import) {
                self.register_recursive(imported.clone(), container, visited);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{InjectionToken, ProviderMetadata};

    struct AppModule;
    struct ConfigModule;
    struct CatsService;
    struct ConfigService;

    #[test]
    fn compiler_preserves_module_metadata() {
        let module = ModuleMetadata::new(ModuleId::of::<AppModule>())
            .with_provider(ProviderMetadata::new(InjectionToken::of::<CatsService>()));

        let compiled = ModuleCompiler::new().compile(module.clone());

        assert_eq!(compiled.metadata(), &module);
    }

    #[test]
    fn scanner_registers_root_and_known_imports_into_container() {
        let config = ModuleMetadata::new(ModuleId::of::<ConfigModule>())
            .with_provider(ProviderMetadata::new(InjectionToken::of::<ConfigService>()));
        let app = ModuleMetadata::new(ModuleId::of::<AppModule>())
            .with_import(ModuleId::of::<ConfigModule>())
            .with_provider(ProviderMetadata::new(InjectionToken::of::<CatsService>()));

        let container = DependenciesScanner::new().with_module(config).scan(app);

        assert!(
            container
                .metadata()
                .module(&ModuleId::of::<AppModule>())
                .is_some()
        );
        assert!(
            container
                .metadata()
                .module(&ModuleId::of::<ConfigModule>())
                .is_some()
        );
        assert!(container.contains_provider(&InjectionToken::of::<CatsService>()));
        assert!(container.contains_provider(&InjectionToken::of::<ConfigService>()));
    }
}
