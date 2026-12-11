use nest::common::services::{LogLevel, LoggerService};
use nest::core::{
    ControllerMetadata, DependencyMetadata, InjectionToken, ModuleId, ModuleMetadata,
    ProviderFactoryKind, ProviderMetadata, injector::InstanceWrapper,
};
use nest::testing::{MockProvider, Test, TestingInjector, TestingInstanceLoader, TestingLogger};

struct AppModule;
struct CatsController;
struct AuthGuard;
struct MockAuthGuard;
struct ValidationPipe;
struct ErrorFilter;
struct LoggingInterceptor;
struct ConfigService;

fn testing_module_builder_metadata() -> ModuleMetadata {
    let mut controller = ControllerMetadata::new(InjectionToken::of::<CatsController>(), "/cats");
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
        .with_provider(ProviderMetadata::new(InjectionToken::of::<AuthGuard>()))
        .with_provider(ProviderMetadata::new(InjectionToken::of::<ValidationPipe>()))
        .with_provider(ProviderMetadata::new(InjectionToken::of::<ErrorFilter>()))
        .with_provider(ProviderMetadata::new(InjectionToken::of::<
            LoggingInterceptor,
        >()))
        .with_controller(controller)
}

fn testing_injector_metadata() -> ModuleMetadata {
    ModuleMetadata::new(ModuleId::of::<AppModule>()).with_provider(
        ProviderMetadata::new(InjectionToken::named("CatsService")).with_dependency(
            DependencyMetadata::required(InjectionToken::of::<ConfigService>()),
        ),
    )
}

#[test]
fn testing_module_builder_overrides_enhancers_with_override_by_api() {
    let module = Test::create_testing_module(testing_module_builder_metadata())
        .override_guard(InjectionToken::of::<AuthGuard>())
        .use_class::<MockAuthGuard>()
        .override_pipe(InjectionToken::of::<ValidationPipe>())
        .use_factory()
        .override_filter(InjectionToken::of::<ErrorFilter>())
        .use_value("filter")
        .override_interceptor(InjectionToken::of::<LoggingInterceptor>())
        .use_value("interceptor")
        .compile();

    let metadata = module.container().metadata();

    assert!(
        metadata
            .provider(&InjectionToken::of::<MockAuthGuard>())
            .is_some()
    );
    assert_eq!(
        metadata
            .provider(&InjectionToken::of::<ValidationPipe>())
            .unwrap()
            .factory_kind,
        ProviderFactoryKind::Factory
    );
    assert_eq!(
        metadata
            .provider(&InjectionToken::of::<ErrorFilter>())
            .unwrap()
            .factory_kind,
        ProviderFactoryKind::Value
    );
    assert_eq!(
        metadata
            .provider(&InjectionToken::of::<LoggingInterceptor>())
            .unwrap()
            .factory_kind,
        ProviderFactoryKind::Value
    );

    let controller = metadata
        .controller(&InjectionToken::of::<CatsController>())
        .unwrap();
    assert_eq!(
        controller.enhancers.guards,
        vec![InjectionToken::of::<AuthGuard>()]
    );
    assert_eq!(
        controller.enhancers.pipes,
        vec![InjectionToken::of::<ValidationPipe>()]
    );
    assert_eq!(
        controller.enhancers.filters,
        vec![InjectionToken::of::<ErrorFilter>()]
    );
    assert_eq!(
        controller.enhancers.interceptors,
        vec![InjectionToken::of::<LoggingInterceptor>()]
    );
}

#[test]
fn testing_logger_silences_non_error_levels_and_delegates_error() {
    let logger = TestingLogger::new();

    logger.log("hidden log", &[]);
    logger.warn("hidden warn", &[]);
    logger.debug("hidden debug", &[]);
    logger.verbose("hidden verbose", &[]);
    logger.error("visible error", &["stack\n    at test:1:1", "Suite"]);

    let records = logger.records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].level, LogLevel::Error);
    assert_eq!(records[0].message, "visible error");
    assert_eq!(records[0].context.as_deref(), Some("Suite"));
    assert_eq!(records[0].stack.as_deref(), Some("stack\n    at test:1:1"));
}

#[test]
fn testing_injector_returns_existing_wrapper_before_invoking_mocker() {
    let token = InjectionToken::named("Existing");
    let module = ModuleMetadata::new(ModuleId::of::<AppModule>())
        .with_provider(ProviderMetadata::new(token.clone()));
    let compiled = Test::create_testing_module(module).compile();
    let mut injector = TestingInjector::new();
    injector.set_container(compiled.container().clone());
    injector.set_mocker(|missing| Some(MockProvider::value(missing.clone())));

    let wrapper = injector
        .resolve_component_wrapper(&token, &InstanceWrapper::pending(token.clone()))
        .unwrap();

    assert_eq!(wrapper.token.as_ref(), Some(&token));
    assert!(!wrapper.is_resolved());
    assert!(injector.internal_core_exports().is_empty());
}

#[test]
fn testing_injector_mocks_missing_dependency_and_exports_it() {
    let token = InjectionToken::of::<ConfigService>();
    let module = Test::create_testing_module(testing_injector_metadata()).compile();
    let mut injector = TestingInjector::new();
    injector.set_container(module.container().clone());
    injector.set_mocker(|missing| Some(MockProvider::value(missing.clone())));

    let wrapper = injector
        .resolve_component_host(&InstanceWrapper::pending(token.clone()))
        .unwrap();

    assert!(wrapper.is_resolved());
    assert!(injector.container().contains_provider(&token));
    assert!(injector.internal_core_exports().contains(&token));
    assert_eq!(
        injector
            .container()
            .metadata()
            .provider(&token)
            .unwrap()
            .factory_kind,
        ProviderFactoryKind::Value
    );
}

#[test]
fn testing_injector_rethrows_when_mocker_is_absent_or_empty() {
    let token = InjectionToken::named("Missing");
    let mut injector = TestingInjector::new();

    assert!(
        injector
            .resolve_component_wrapper(&token, &InstanceWrapper::pending(token.clone()))
            .is_err()
    );

    injector.set_mocker(|_| None);

    assert!(
        injector
            .resolve_component_wrapper(&token, &InstanceWrapper::pending(token.clone()))
            .is_err()
    );
}

#[test]
fn testing_instance_loader_sets_container_mocker_and_loads_mocked_dependencies() {
    let compiled = Test::create_testing_module(testing_injector_metadata()).compile();
    let config_token = InjectionToken::of::<ConfigService>();
    let mock_config_token = config_token.clone();
    let mut loader = TestingInstanceLoader::new(compiled.container().clone());

    let report = loader.create_instances_of_dependencies(Some(move |missing: &InjectionToken| {
        (missing == &mock_config_token).then(|| MockProvider::value(missing.clone()))
    }));

    assert!(loader.container().contains_provider(&config_token));
    assert!(
        loader
            .injector()
            .internal_core_exports()
            .contains(&config_token)
    );
    assert!(
        report
            .resolved
            .contains(&InjectionToken::named("CatsService"))
    );
    assert!(report.resolved.contains(&config_token));
}
