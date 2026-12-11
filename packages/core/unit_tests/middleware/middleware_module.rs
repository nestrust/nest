use crate::{
    Controller, Injectable, Module, NestFactory, NestFactoryOptions,
    adapters::{AbstractHttpAdapter, HttpRequest, HttpValue, MemoryHttpAdapter, ResponseRef},
    application_config::{VersioningOptions, VersioningType},
    injector::module_ref::ModuleRef,
    interfaces::NativeModule,
    middleware::{
        Middleware, MiddlewareBuilder, MiddlewareEntry, MiddlewareFuture, MiddlewareNext,
        NestMiddleware, NestModule, RouteInfo, middleware_module::MiddlewareModule,
    },
    unit_tests::support::executor::block_on,
};
use std::sync::{
    Arc, Barrier,
    atomic::{AtomicUsize, Ordering},
};
#[derive(Default)]
#[Injectable]
struct SharedCount(AtomicUsize);
struct ScopedMiddleware {
    request: Arc<HttpRequest>,
    shared: Arc<SharedCount>,
}
#[Injectable(scope = REQUEST)]
impl ScopedMiddleware {
    #[Inject]
    fn new(#[Inject("REQUEST")] request: Arc<HttpRequest>, shared: Arc<SharedCount>) -> Self {
        Self { request, shared }
    }
}
impl NestMiddleware for ScopedMiddleware {
    fn r#use(
        self: Arc<Self>,
        request: Arc<HttpRequest>,
        response: ResponseRef,
        next: MiddlewareNext,
    ) -> MiddlewareFuture {
        Box::pin(async move {
            assert!(Arc::ptr_eq(&self.request, &request));
            self.shared.0.fetch_add(1, Ordering::SeqCst);
            MemoryHttpAdapter
                .setHeader(&response, "x-di-path", &self.request.path)
                .map_err(crate::exceptions::base_exception_filter::HttpError::Unknown)?;
            next().await
        })
    }
}
#[derive(Default)]
struct ControllerImpl;
#[Controller("users")]
impl ControllerImpl {
    #[Get(":id")]
    fn find(&self, #[Param("id")] id: String) -> String {
        id
    }
}
#[Module(middleware = true, providers=[SharedCount,ScopedMiddleware], controllers=[ControllerImpl])]
#[derive(Default)]
struct AppModule;
impl NestModule for AppModule {
    fn configure(&self, consumer: &mut MiddlewareBuilder, module: ModuleRef) -> Result<(), String> {
        let first: Middleware = Arc::new(|_, res, next| {
            Box::pin(async move {
                MemoryHttpAdapter
                    .setHeader(&res, "x-first", "yes")
                    .map_err(crate::exceptions::base_exception_filter::HttpError::Unknown)?;
                next().await
            })
        });
        let last: Middleware = Arc::new(|_, res, next| {
            Box::pin(async move {
                assert!(res.lock().unwrap().headers.contains_key("x-di-path"));
                next().await
            })
        });
        consumer
            .applyEntries(vec![
                first.into(),
                MiddlewareEntry::di::<ScopedMiddleware>(module),
                last.into(),
            ])
            .forRoutes(vec![RouteInfo::new("/users", None)])
    }
}
#[test]
fn module_macro_configures_di_middleware_once_and_uses_request_scope() {
    let app = block_on(NestFactory::create(
        &AppModule::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    ))
    .unwrap();
    app.setGlobalPrefix("api");
    block_on(app.init()).unwrap();
    block_on(app.init()).unwrap();
    let gate = Arc::new(Barrier::new(8));
    std::thread::scope(|s| {
        for i in 0..8 {
            let app = app.clone();
            let gate = gate.clone();
            s.spawn(move || {
                let path = format!("/api/users/{i}");
                gate.wait();
                let r = block_on(app.dispatch(HttpRequest::new("GET", &path))).unwrap();
                assert_eq!(r.status, Some(200));
                assert_eq!(r.headers["x-di-path"], [path]);
                assert_eq!(r.headers["x-first"], ["yes"]);
            });
        }
    });
    let count = app
        .getApplicationContext()
        .get(
            &crate::injector::instance_wrapper::InjectionToken::of::<SharedCount>(),
            None,
        )
        .unwrap()
        .one()
        .unwrap()
        .downcast::<SharedCount>()
        .unwrap();
    assert_eq!(count.0.load(Ordering::SeqCst), 8);
}
#[test]
fn config_is_built_from_scanned_module_and_not_published_until_commit() {
    let app = block_on(NestFactory::create(
        &AppModule::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    ))
    .unwrap();
    let middleware = MiddlewareModule::new();
    let configs = middleware
        .loadMiddlewareConfiguration(app.getApplicationContext().container())
        .unwrap();
    assert_eq!(configs.len(), 1);
    assert_eq!(configs[0].1.len(), 1);
    assert!(middleware.container.getConfigs().is_empty());
    middleware
        .container
        .replaceGeneratedConfigurations(configs.clone());
    middleware.container.replaceGeneratedConfigurations(configs);
    assert_eq!(middleware.container.getConfigs().len(), 1);
}
#[derive(Default)]
#[Module(middleware)]
struct BadConfig;
impl NestModule for BadConfig {
    fn configure(
        &self,
        consumer: &mut MiddlewareBuilder,
        _module: ModuleRef,
    ) -> Result<(), String> {
        let m: Middleware = Arc::new(|_, _, next| next());
        consumer
            .apply(vec![m])
            .forRoutes(vec![RouteInfo::new("/", None)])?;
        Err("configuration failed".into())
    }
}
#[test]
fn configure_failure_aborts_without_partial_registry_and_can_retry() {
    let app = block_on(NestFactory::create(
        &BadConfig::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    ))
    .unwrap();
    let middleware = MiddlewareModule::new();
    assert_eq!(
        middleware
            .loadMiddlewareConfiguration(app.getApplicationContext().container())
            .err()
            .as_deref(),
        Some("configuration failed")
    );
    assert!(middleware.container.getConfigs().is_empty());
    assert_eq!(
        block_on(app.init()).err().as_deref(),
        Some("configuration failed")
    );
    assert_eq!(
        block_on(app.init()).err().as_deref(),
        Some("configuration failed")
    );
}
#[derive(Default)]
#[Module(middleware = true)]
struct ShortCircuitModule;
impl NestModule for ShortCircuitModule {
    fn configure(&self, consumer: &mut MiddlewareBuilder, module: ModuleRef) -> Result<(), String> {
        let m: Middleware = Arc::new(|_, res, _| {
            Box::pin(async move {
                MemoryHttpAdapter
                    .reply(&res, Some(Arc::new(HttpValue::from("stop"))), Some(202))
                    .map_err(crate::exceptions::base_exception_filter::HttpError::Unknown)
            })
        });
        // The provider is intentionally unregistered: later DI middleware must never resolve.
        consumer
            .applyEntries(vec![
                m.into(),
                MiddlewareEntry::di::<ScopedMiddleware>(module),
            ])
            .forRoutes(vec![RouteInfo::new("/early", None)])
    }
}
#[test]
fn middleware_short_circuit_does_not_resolve_later_class() {
    let app = block_on(NestFactory::create(
        &ShortCircuitModule::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    ))
    .unwrap();
    let response = block_on(app.dispatch(HttpRequest::new("GET", "/early"))).unwrap();
    assert_eq!(response.status, Some(202));
}
#[test]
fn router_and_middleware_share_media_type_version_matcher() {
    let app = block_on(NestFactory::create(
        &AppModule::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    ))
    .unwrap();
    app.getConfig().enableVersioning(VersioningOptions {
        strategy: VersioningType::MediaType("v=".into()),
        defaultVersion: vec!["2".into()],
    });
    let mut req = HttpRequest::new("GET", "/users/42");
    req.setHeader("Accept", r#"text/html, application/json;v="2""#);
    let res = block_on(app.dispatch(req)).unwrap();
    assert_eq!(res.status, Some(200));
    assert_eq!(res.headers["x-di-path"], ["/users/42"]);
}

#[test]
fn unpolled_middleware_next_does_not_consume_or_execute_continuation() {
    let mut builder = MiddlewareBuilder::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let first: Middleware = Arc::new(|_, _, next| {
        Box::pin(async move {
            drop(next());
            next().await?;
            assert!(next().await.is_err());
            Ok(())
        })
    });
    let second: Middleware = Arc::new({
        let runs = runs.clone();
        move |_, _, next| {
            runs.fetch_add(1, Ordering::SeqCst);
            next()
        }
    });
    builder
        .apply(vec![first, second])
        .forRoutes(vec![RouteInfo::new("/x", None)])
        .unwrap();
    let middleware = MiddlewareModule::new();
    middleware.registerMiddleware("root", builder.build());
    let target: MiddlewareNext = Arc::new(|| Box::pin(async { Ok(()) }));
    block_on(middleware.registerRouteMiddleware(
        Arc::new(HttpRequest::new("GET", "/x")),
        crate::router::router_execution_context::RouterExecutionContext::emptyResponse(),
        target,
    ))
    .unwrap();
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}
