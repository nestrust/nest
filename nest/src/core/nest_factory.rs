//! NestFactory bootstrap scaffold.

use crate::core::{
    application_config::ApplicationConfig, metadata::ModuleMetadata,
    nest_application::NestApplication, nest_application_context::NestApplicationContext,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestFactory;

impl NestFactory {
    pub fn create(root_module: ModuleMetadata) -> NestApplication {
        Self::create_with_config(root_module, ApplicationConfig::default())
    }

    pub fn create_with_config(
        root_module: ModuleMetadata,
        application_config: ApplicationConfig,
    ) -> NestApplication {
        NestApplication::from_context(Self::create_application_context_with_config(
            root_module,
            application_config,
        ))
    }

    pub fn create_application_context(root_module: ModuleMetadata) -> NestApplicationContext {
        Self::create_application_context_with_config(root_module, ApplicationConfig::default())
    }

    pub fn create_application_context_with_config(
        root_module: ModuleMetadata,
        application_config: ApplicationConfig,
    ) -> NestApplicationContext {
        NestApplicationContext::with_config(root_module, application_config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{InjectionToken, ModuleId, ProviderMetadata};

    struct AppModule;
    struct CatsService;

    #[test]
    fn factory_creates_application_from_module_metadata() {
        let app = NestFactory::create(
            ModuleMetadata::new(ModuleId::of::<AppModule>())
                .with_provider(ProviderMetadata::new(InjectionToken::of::<CatsService>())),
        );

        assert_eq!(app.root_module(), &ModuleId::of::<AppModule>());
        assert!(
            app.container()
                .contains_provider(&InjectionToken::of::<CatsService>())
        );
        assert!(!app.is_initialized());
        assert!(!app.is_closed());
    }

    #[test]
    fn factory_creates_application_context_with_config() {
        let mut config = ApplicationConfig::new();
        config.set_global_prefix("/v1");

        let context = NestFactory::create_application_context_with_config(
            ModuleMetadata::new(ModuleId::of::<AppModule>()),
            config,
        );

        assert_eq!(context.application_config().global_prefix(), Some("/v1"));
    }
}
