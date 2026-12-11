use nest::core::injector::{DynamicModuleBuilder, ForwardRef, Injector, InjectorError};
use nest::core::{
    DependenciesScanner, DependencyMetadata, InjectionToken, InstanceLinksHost, InstanceLoader,
    ModuleId, ModuleMetadata, NestFactory, NestInMemoryModuleRef, NestInMemoryModulesContainer,
    NestInMemoryRequestContextRegistry, NestModuleMetadata, NestModuleRef, NestModulesContainer,
    NestProviderDescriptor, NestProviderScope, NestProviderToken, NestProviderWrapper,
    NestRequestContextRegistry, ProviderMetadata,
};
use nest::testing::{
    NestTestingModule, NestTestingModuleBuilderPlaceholder, NestTestingModulePlaceholder,
};
use std::sync::Arc;

struct AppModule;
struct CatsService;
struct ConfigService;
struct Request;

#[test]
fn core_parity_covers_factory_scanner_injector_loader_and_module_ref() {
    let cats = InjectionToken::of::<CatsService>();
    let config = InjectionToken::of::<ConfigService>();
    let module = ModuleMetadata::new(ModuleId::of::<AppModule>())
        .with_provider(
            ProviderMetadata::new(cats.clone())
                .with_dependency(DependencyMetadata::required(config.clone())),
        )
        .with_provider(ProviderMetadata::new(config.clone()));

    let mut container = DependenciesScanner::new().scan(module);
    assert!(container.contains_provider(&cats));
    assert!(!container.get_provider(&cats).unwrap().is_resolved());

    let report = InstanceLoader.load(&mut container);
    assert_eq!(report.resolved.len(), 2);

    let module_ref = container.module_ref();
    assert!(module_ref.get(&cats).unwrap().is_resolved());

    let links = InstanceLinksHost::from_container(&container);
    assert_eq!(links.module_for(&cats), Some(&ModuleId::of::<AppModule>()));
}

#[test]
fn core_parity_covers_forward_ref_dynamic_module_and_circular_diagnostic() {
    let forward = ForwardRef::new(ModuleId::named("ConfigModule"));
    assert_eq!(forward.resolve().as_str(), "ConfigModule");

    let dynamic = DynamicModuleBuilder::new(ModuleMetadata::new(ModuleId::named("Dyn")))
        .global()
        .export(InjectionToken::named("OPTIONS"))
        .build();
    assert!(dynamic.module.global);

    let a = InjectionToken::named("A");
    let b = InjectionToken::named("B");
    let module = ModuleMetadata::new(ModuleId::named("Cycle"))
        .with_provider(
            ProviderMetadata::new(a.clone())
                .with_dependency(DependencyMetadata::required(b.clone())),
        )
        .with_provider(
            ProviderMetadata::new(b.clone())
                .with_dependency(DependencyMetadata::required(a.clone())),
        );
    let app = NestFactory::create(module);

    let err = Injector
        .assert_no_circular_dependencies(app.container())
        .unwrap_err();
    assert!(matches!(err, InjectorError::CircularDependency(_)));
}

#[test]
fn cqrs_boundary_core_api_resolves_providers_and_contexts() {
    let descriptor = NestProviderDescriptor::of::<CatsService>()
        .named("CatsService")
        .scoped(NestProviderScope::Request);
    let wrapper = nest::core::NestInstanceWrapper::unresolved(descriptor.clone());
    assert!(!wrapper.is_resolved());
    assert_eq!(wrapper.descriptor().name(), Some("CatsService"));

    let module_ref = NestInMemoryModuleRef::new(
        NestModuleMetadata::new("app", "AppModule").with_provider(descriptor.clone()),
    )
    .with_provider(CatsService);
    assert!(
        module_ref
            .get_by_token(&NestProviderToken::of::<CatsService>())
            .is_some()
    );
    assert!(module_ref.get::<CatsService>().is_some());

    let context_id = nest::core::NestContextId::new(42);
    let mut registry = NestInMemoryRequestContextRegistry::new();
    registry.register_request_by_context_id(Arc::new(Request), context_id);
    assert!(registry.get_request_by_context_id(context_id).is_some());

    let mut modules = NestInMemoryModulesContainer::new();
    modules.register_module(module_ref.metadata().clone());
    let introspection = modules.introspect();
    assert_eq!(introspection.modules[0].name(), "AppModule");
    assert_eq!(introspection.providers, vec![descriptor]);
}

#[test]
fn cqrs_boundary_testing_placeholder_records_metadata() {
    let module = NestTestingModuleBuilderPlaceholder::new()
        .import(NestModuleMetadata::new("dep", "DependencyModule"))
        .provider(NestProviderDescriptor::of::<ConfigService>().named("ConfigService"))
        .compile();

    assert_eq!(module.module_id().as_str(), "testing");
    assert_eq!(module.metadata().imports()[0].as_str(), "dep");
    assert_eq!(
        module.metadata().providers()[0].name(),
        Some("ConfigService")
    );

    let manual = NestTestingModulePlaceholder::new(NestModuleMetadata::new("manual", "Manual"));
    assert_eq!(manual.metadata().name(), "Manual");
}
