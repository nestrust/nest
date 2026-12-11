//! Metadata-only testing utilities mirroring `@nestjs/testing`.

pub mod interfaces;
pub mod services;
pub mod test;
pub mod testing_injector;
pub mod testing_instance_loader;
pub mod testing_module;
pub mod testing_module_builder;

pub use interfaces::*;
pub use services::*;
pub use test::*;
pub use testing_injector::*;
pub use testing_instance_loader::*;
pub use testing_module::*;
pub use testing_module_builder::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        ControllerMetadata, DependencyMetadata, InjectionToken, ModuleId, ModuleMetadata,
        ProviderFactoryKind, ProviderMetadata, ProviderScope,
    };

    struct AppModule;
    struct CatsController;
    struct MockCatsController;
    struct CatsService;
    struct MockCatsService;
    struct ConfigService;
    struct FactoryDep;
    struct ConfigModule;
    struct TestConfigModule;
    struct ReplacementAppModule;
    struct AuthGuard;
    struct MockAuthGuard;
    struct ValidationPipe;
    struct ErrorFilter;
    struct LoggingInterceptor;

    fn root_metadata() -> ModuleMetadata {
        let mut controller =
            ControllerMetadata::new(InjectionToken::of::<CatsController>(), "/cats");
        controller
            .enhancers
            .guards
            .push(InjectionToken::of::<AuthGuard>());
        controller
            .enhancers
            .pipes
            .push(InjectionToken::of::<ValidationPipe>());
        controller
            .enhancers
            .filters
            .push(InjectionToken::of::<ErrorFilter>());
        controller
            .enhancers
            .interceptors
            .push(InjectionToken::of::<LoggingInterceptor>());

        ModuleMetadata::new(ModuleId::of::<AppModule>())
            .with_import(ModuleId::of::<ConfigModule>())
            .with_provider(
                ProviderMetadata::new(InjectionToken::of::<CatsService>()).with_dependency(
                    DependencyMetadata::required(InjectionToken::of::<ConfigService>()),
                ),
            )
            .with_provider(ProviderMetadata::new(InjectionToken::of::<AuthGuard>()))
            .with_provider(ProviderMetadata::new(InjectionToken::of::<ValidationPipe>()))
            .with_provider(ProviderMetadata::new(InjectionToken::of::<ErrorFilter>()))
            .with_provider(ProviderMetadata::new(InjectionToken::of::<
                LoggingInterceptor,
            >()))
            .with_controller(controller)
    }

    #[test]
    fn compiles_metadata_into_testing_module_container() {
        let module = Test::create_testing_module(root_metadata()).compile();

        assert!(
            module
                .container()
                .metadata()
                .module(module.root_module())
                .is_some()
        );
        assert!(
            module
                .container()
                .metadata()
                .provider(&InjectionToken::of::<CatsService>())
                .is_some()
        );
    }

    #[test]
    fn overrides_provider_with_value_metadata() {
        let module = Test::create_testing_module(root_metadata())
            .override_provider(InjectionToken::of::<CatsService>())
            .use_value("mock")
            .compile();

        let provider = module
            .container()
            .metadata()
            .provider(&InjectionToken::of::<CatsService>())
            .unwrap();

        assert_eq!(provider.factory_kind, ProviderFactoryKind::Value);
        assert!(provider.dependencies.is_empty());
    }

    #[test]
    fn overrides_provider_with_class_metadata() {
        let module = Test::create_testing_module(root_metadata())
            .override_provider(InjectionToken::of::<CatsService>())
            .use_class::<MockCatsService>()
            .compile();

        let provider = module
            .container()
            .metadata()
            .provider(&InjectionToken::of::<CatsService>())
            .unwrap();

        assert_eq!(provider.factory_kind, ProviderFactoryKind::Type);
        assert_eq!(
            provider.dependencies,
            vec![DependencyMetadata::required(InjectionToken::of::<
                MockCatsService,
            >())]
        );
    }

    #[test]
    fn overrides_provider_with_factory_inject_metadata() {
        let module = Test::create_testing_module(root_metadata())
            .override_provider(InjectionToken::of::<CatsService>())
            .use_factory_options(
                OverrideByFactoryOptions::new().with_inject(InjectionToken::of::<FactoryDep>()),
            )
            .compile();

        let provider = module
            .container()
            .metadata()
            .provider(&InjectionToken::of::<CatsService>())
            .unwrap();

        assert_eq!(provider.factory_kind, ProviderFactoryKind::Factory);
        assert_eq!(
            provider.dependencies,
            vec![DependencyMetadata::required(
                InjectionToken::of::<FactoryDep>()
            )]
        );
    }

    #[test]
    fn overrides_controller_metadata() {
        let module = Test::create_testing_module(root_metadata())
            .override_controller(InjectionToken::of::<CatsController>())
            .use_class::<MockCatsController>("/mock-cats")
            .compile();

        let controller = module
            .container()
            .metadata()
            .controller(&InjectionToken::of::<MockCatsController>())
            .unwrap();

        assert_eq!(controller.base_path, "/mock-cats");
    }

    #[test]
    fn overrides_guard_pipe_filter_and_interceptor_metadata() {
        let module = Test::create_testing_module(root_metadata())
            .override_guard(InjectionToken::of::<AuthGuard>())
            .use_class::<MockAuthGuard>()
            .override_pipe(InjectionToken::of::<ValidationPipe>())
            .use_factory()
            .override_filter(InjectionToken::of::<ErrorFilter>())
            .use_value("filter")
            .override_interceptor(InjectionToken::of::<LoggingInterceptor>())
            .use_value("interceptor")
            .compile();

        let guard = module
            .container()
            .metadata()
            .provider(&InjectionToken::of::<AuthGuard>())
            .unwrap();
        assert_eq!(guard.factory_kind, ProviderFactoryKind::Type);
        assert_eq!(
            guard.dependencies,
            vec![DependencyMetadata::required(InjectionToken::of::<
                MockAuthGuard,
            >())]
        );
        assert_eq!(
            module
                .container()
                .metadata()
                .provider(&InjectionToken::of::<ValidationPipe>())
                .unwrap()
                .factory_kind,
            ProviderFactoryKind::Factory
        );
        assert_eq!(
            module
                .container()
                .metadata()
                .provider(&InjectionToken::of::<ErrorFilter>())
                .unwrap()
                .factory_kind,
            ProviderFactoryKind::Value
        );
        assert_eq!(
            module
                .container()
                .metadata()
                .provider(&InjectionToken::of::<LoggingInterceptor>())
                .unwrap()
                .factory_kind,
            ProviderFactoryKind::Value
        );
    }

    #[test]
    fn overrides_imported_modules() {
        let replacement = ModuleMetadata::new(ModuleId::of::<TestConfigModule>()).with_provider(
            ProviderMetadata::new(InjectionToken::of::<ConfigService>())
                .with_scope(ProviderScope::Transient),
        );

        let module = Test::create_testing_module(root_metadata())
            .override_module(ModuleId::of::<ConfigModule>())
            .use_module(replacement)
            .compile();

        assert!(
            module
                .container()
                .metadata()
                .module(&ModuleId::of::<TestConfigModule>())
                .is_some()
        );
        assert_eq!(
            module
                .container()
                .metadata()
                .module(module.root_module())
                .unwrap()
                .imports[0],
            ModuleId::of::<TestConfigModule>()
        );
    }

    #[test]
    fn overrides_root_module_before_compile() {
        let replacement = ModuleMetadata::new(ModuleId::of::<ReplacementAppModule>())
            .with_provider(ProviderMetadata::new(InjectionToken::of::<ConfigService>()));

        let module = Test::create_testing_module(root_metadata())
            .override_module(ModuleId::of::<AppModule>())
            .use_module(replacement)
            .compile();

        assert_eq!(
            module.root_module(),
            &ModuleId::of::<ReplacementAppModule>()
        );
        assert!(
            module
                .container()
                .metadata()
                .provider(&InjectionToken::of::<ConfigService>())
                .is_some()
        );
        assert!(
            module
                .container()
                .metadata()
                .provider(&InjectionToken::of::<CatsService>())
                .is_none()
        );
    }

    #[test]
    fn mock_factory_supplies_missing_dependency_metadata() {
        let module = Test::create_testing_module(root_metadata())
            .use_mocker(|token| {
                (token == &InjectionToken::of::<ConfigService>()).then(|| {
                    MockProvider::value(InjectionToken::named("factory-returned-different-token"))
                })
            })
            .compile();

        let provider = module
            .container()
            .metadata()
            .provider(&InjectionToken::of::<ConfigService>())
            .unwrap();

        assert_eq!(provider.factory_kind, ProviderFactoryKind::Value);
    }

    #[test]
    fn creates_metadata_only_test_application() {
        let app = Test::create_testing_module(root_metadata())
            .with_options(TestingModuleOptions::new().snapshot().preview())
            .compile()
            .create_nest_application()
            .init()
            .close();

        assert!(app.is_initialized());
        assert!(app.is_closed());
        assert!(app.container().metadata().modules().count() >= 1);
        assert_eq!(app.http_adapter().name(), "express");
        assert!(app.patch());
    }

    #[test]
    fn compile_options_override_builder_options_like_upstream_compile_argument() {
        let module = Test::create_testing_module(root_metadata())
            .with_options(TestingModuleOptions::new().snapshot())
            .compile_with_options(TestingModuleOptions::new().preview());

        assert!(!module.options().snapshot);
        assert!(module.options().preview);
    }

    #[test]
    fn set_logger_records_upstream_apply_logger_path() {
        let module = Test::create_testing_module(root_metadata())
            .set_logger(TestingLogger::new())
            .compile();

        assert!(module.testing_logger_applied());
    }

    #[test]
    fn creates_test_application_with_supplied_adapter() {
        let app = Test::create_testing_module(root_metadata())
            .compile()
            .create_nest_application_with_adapter(TestHttpAdapter::new("custom"));

        assert_eq!(app.http_adapter().name(), "custom");
        assert!(app.patch());
    }
}
