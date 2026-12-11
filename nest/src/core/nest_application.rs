//! HTTP application lifecycle scaffold.

use crate::core::{
    application_config::ApplicationConfig, injector::NestContainer, metadata::ModuleId,
    nest_application_context::NestApplicationContext,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestApplication {
    context: NestApplicationContext,
}

impl NestApplication {
    pub fn from_context(context: NestApplicationContext) -> Self {
        Self { context }
    }

    pub fn init(mut self) -> Self {
        self.context = self.context.init();
        self
    }

    pub fn close(mut self) -> Self {
        self.context = self.context.close();
        self
    }

    pub fn is_initialized(&self) -> bool {
        self.context.is_initialized()
    }

    pub fn is_closed(&self) -> bool {
        self.context.is_closed()
    }

    pub fn container(&self) -> &NestContainer {
        self.context.container()
    }

    pub fn root_module(&self) -> &ModuleId {
        self.context.root_module()
    }

    pub fn application_config(&self) -> &ApplicationConfig {
        self.context.application_config()
    }

    pub fn application_config_mut(&mut self) -> &mut ApplicationConfig {
        self.context.application_config_mut()
    }

    pub fn into_context(self) -> NestApplicationContext {
        self.context
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{ModuleMetadata, NestFactory};

    struct AppModule;

    #[test]
    fn application_exposes_context_lifecycle_and_config() {
        let mut app = NestFactory::create(ModuleMetadata::new(ModuleId::of::<AppModule>())).init();
        app.application_config_mut().set_global_prefix("/api");
        let app = app.close();

        assert!(app.is_initialized());
        assert!(app.is_closed());
        assert_eq!(app.application_config().global_prefix(), Some("/api"));
    }
}
