//! Source regression cases for scoped filter selection and exception origin.
#![allow(non_snake_case)]
use nest_core::adapters::{HttpRequest, HttpValue, MemoryHttpAdapter, ResponseRef};
use nest_core::exceptions::base_exception_filter::HttpError;
use nest_core::helpers::context_utils::ExceptionFilterClass;
use nest_core::interfaces::module_definition_interface::NativeModule;
use nest_core::middleware::builder::Middleware;
use nest_core::router::interfaces::exceptions_filter_interface::{
    ExceptionFilterMetadata, FilterFuture,
};
use nest_core::{Controller, Injectable, Module, NestFactory, NestFactoryOptions};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

static FILTER_BUILDS: AtomicUsize = AtomicUsize::new(0);
static FILTER_CALLS: AtomicUsize = AtomicUsize::new(0);
struct ScopedFilter(Arc<HttpRequest>);
#[Injectable(scope=REQUEST)]
impl ScopedFilter {
    #[Inject]
    fn new(#[Inject("REQUEST")] request: Arc<HttpRequest>) -> Self {
        FILTER_BUILDS.fetch_add(1, Ordering::SeqCst);
        Self(request)
    }
}
impl ExceptionFilterClass for ScopedFilter {
    fn catch(
        self: Arc<Self>,
        _: HttpError,
        request: Arc<HttpRequest>,
        response: ResponseRef,
    ) -> FilterFuture {
        Box::pin(async move {
            assert!(Arc::ptr_eq(&self.0, &request));
            FILTER_CALLS.fetch_add(1, Ordering::SeqCst);
            let mut response = response.lock().unwrap();
            response.status = Some(418);
            response.body = Some(Arc::new(HttpValue::from("controller-filter")));
            response.sent = true;
            Ok(true)
        })
    }
}
struct ScopedController;
#[Controller(path="scope-filter", scope=REQUEST)]
impl ScopedController {
    #[Inject]
    fn new(#[Inject("REQUEST")] request: Arc<HttpRequest>) -> Self {
        assert_ne!(request.header("x-fail-constructor"), Some("yes"));
        Self
    }
    #[Get("fail")]
    #[UseFilters(Di(ScopedFilter))]
    fn fail(&self) -> Result<String, HttpError> {
        Err(HttpError::new(400, "controller"))
    }
}
#[Module(controllers=[ScopedController])]
#[derive(Default)]
struct Root;
#[tokio::test]
async fn filter_is_constructed_on_route_entry_but_not_during_failed_controller_creation() {
    let app = NestFactory::create(
        &Root::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    let initial_builds = FILTER_BUILDS.load(Ordering::SeqCst);
    let mut request = HttpRequest::new("GET", "/scope-filter/fail");
    request.setHeader("x-fail-constructor", "yes");
    assert_eq!(app.dispatch(request).await.unwrap().status, Some(500));
    assert_eq!(FILTER_BUILDS.load(Ordering::SeqCst), initial_builds);
    let middleware: Middleware = Arc::new(|request, _, next| {
        Box::pin(async move {
            if request.header("x-middleware") == Some("yes") {
                return Err(HttpError::new(400, "middleware"));
            }
            next().await
        })
    });
    app.useMiddleware(vec![middleware]).unwrap();
    app.useGlobalFilters(vec![ExceptionFilterMetadata {
        statuses: vec![400],
        func: Arc::new(|_, _, response| {
            Box::pin(async move {
                let mut response = response.lock().unwrap();
                response.status = Some(409);
                response.body = Some(Arc::new(HttpValue::from("global-filter")));
                response.sent = true;
                Ok(true)
            })
        }),
    }]);
    let mut request = HttpRequest::new("GET", "/scope-filter/fail");
    request.setHeader("x-middleware", "yes");
    assert_eq!(app.dispatch(request).await.unwrap().status, Some(409));
    assert_eq!(FILTER_BUILDS.load(Ordering::SeqCst), initial_builds);
    let calls = FILTER_CALLS.load(Ordering::SeqCst);
    assert_eq!(
        app.dispatch(HttpRequest::new("GET", "/scope-filter/fail"))
            .await
            .unwrap()
            .status,
        Some(418)
    );
    assert_eq!(FILTER_BUILDS.load(Ordering::SeqCst), initial_builds + 1);
    assert_eq!(FILTER_CALLS.load(Ordering::SeqCst), calls + 1);
    app.close().await.unwrap();
}
