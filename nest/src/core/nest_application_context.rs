//! Application context lifecycle scaffold.

use crate::core::{
    application_config::ApplicationConfig,
    injector::NestContainer,
    metadata::{ModuleId, ModuleMetadata},
    scanner::DependenciesScanner,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestApplicationContext {
    container: NestContainer,
    root_module: ModuleId,
    application_config: ApplicationConfig,
    initialized: bool,
    closed: bool,
}

impl NestApplicationContext {
    pub fn new(root_module: ModuleMetadata) -> Self {
        Self::with_config(root_module, ApplicationConfig::default())
    }

    pub fn with_config(root_module: ModuleMetadata, application_config: ApplicationConfig) -> Self {
        let root_module_id = root_module.id.clone();
        let container = DependenciesScanner::new().scan(root_module);
        Self::from_parts(container, root_module_id, application_config)
    }

    pub fn from_parts(
        container: NestContainer,
        root_module: ModuleId,
        application_config: ApplicationConfig,
    ) -> Self {
        Self {
            container,
            root_module,
            application_config,
            initialized: false,
            closed: false,
        }
    }

    pub fn init(mut self) -> Self {
        self.initialized = true;
        self.closed = false;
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

    pub fn root_module(&self) -> &ModuleId {
        &self.root_module
    }

    pub fn application_config(&self) -> &ApplicationConfig {
        &self.application_config
    }

    pub fn application_config_mut(&mut self) -> &mut ApplicationConfig {
        &mut self.application_config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{InjectionToken, ProviderMetadata};

    struct AppModule;
    struct CatsService;

    #[test]
    fn context_bootstraps_root_module_into_container() {
        let module = ModuleMetadata::new(ModuleId::of::<AppModule>())
            .with_provider(ProviderMetadata::new(InjectionToken::of::<CatsService>()));

        let context = NestApplicationContext::new(module);

        assert_eq!(context.root_module(), &ModuleId::of::<AppModule>());
        assert!(
            context
                .container()
                .contains_provider(&InjectionToken::of::<CatsService>())
        );
    }

    #[test]
    fn context_tracks_lifecycle_state() {
        let context = NestApplicationContext::new(ModuleMetadata::new(ModuleId::of::<AppModule>()))
            .init()
            .close();

        assert!(context.is_initialized());
        assert!(context.is_closed());
    }
}
