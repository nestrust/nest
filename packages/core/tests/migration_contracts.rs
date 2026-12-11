//! CP47 regression contracts. Run on the user's local Rust toolchain.
#![allow(non_snake_case)]
use nest_core::adapters::{
    AbstractHttpAdapter, HttpRequest, HttpResponse, HttpValue, MemoryHttpAdapter, StreamFuture,
};
use nest_core::injector::instance_wrapper::Instance;
use nest_core::interfaces::module_definition_interface::NativeModule;
use nest_core::middleware::{builder::Middleware, routes_mapper::RouteInfo};
use nest_core::{
    ApplicationConfig, Controller, HostMatcher, HybridApplicationOptions, Module,
    NativeResultStream, NativeTransport, NativeWebSocketAdapter, NestApplication,
    NestApplicationContext, NestFactory, NestFactoryOptions, ShutdownSignal,
};
use std::sync::{Arc, Mutex};

fn host_matcher() -> HostMatcher {
    HostMatcher::new(|host| {
        Ok(host
            .strip_suffix(".example.test")
            .filter(|tenant| !tenant.is_empty())
            .map(|tenant| {
                [("tenant".to_owned(), HttpValue::from(tenant))]
                    .into_iter()
                    .collect()
            }))
    })
}
#[derive(Default)]
struct ControllerFixture;
const ACCEPTED: u16 = 202;
#[Controller(path = "fixture", host_matcher = host_matcher())]
impl ControllerFixture {
    #[Get("values")]
    #[HttpCode(ACCEPTED)]
    fn values(&self) -> NativeResultStream {
        NativeResultStream::fromValues([
            Arc::new(HttpValue::from("first")) as Instance,
            Arc::new(HttpValue::from("last")) as Instance,
        ])
    }
    #[Get("tenant")]
    fn tenant(&self, #[HostParam("tenant")] tenant: String) -> String {
        tenant
    }
    #[Sse(path = "events", method = POST)]
    fn events(&self) -> NativeResultStream {
        NativeResultStream::fromValues([Arc::new(HttpValue::from("event")) as Instance])
    }
    #[Post("hook")]
    fn hook(&self) -> String {
        "accepted".into()
    }
}
#[Module(controllers = [ControllerFixture])]
#[derive(Default)]
struct Root;
async fn app() -> NestApplication {
    NestFactory::create(
        &Root::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap()
}
fn request(method: &str, path: &str) -> HttpRequest {
    let mut request = HttpRequest::new(method, path);
    request.setHeader("host", "tenant.example.test");
    request
}
fn body(response: &HttpResponse) -> HttpValue {
    response
        .body
        .as_ref()
        .unwrap()
        .downcast_ref::<HttpValue>()
        .unwrap()
        .clone()
}
#[tokio::test]
async fn host_matcher_and_const_metadata_and_last_value() {
    let app = app().await;
    let response = app
        .dispatch(request("GET", "/fixture/values"))
        .await
        .unwrap();
    assert_eq!(response.status, Some(202));
    assert_eq!(body(&response), HttpValue::from("last"));
    assert_eq!(
        body(
            &app.dispatch(request("GET", "/fixture/tenant"))
                .await
                .unwrap()
        ),
        HttpValue::from("tenant")
    );
    assert_eq!(
        app.dispatch(HttpRequest::new("GET", "/fixture/tenant"))
            .await
            .unwrap()
            .status,
        Some(404)
    );
    app.close().await.unwrap();
}
#[tokio::test]
async fn sse_accepts_explicit_method_and_native_value_stream() {
    let app = app().await;
    let response = app
        .dispatch(request("POST", "/fixture/events"))
        .await
        .unwrap();
    assert_eq!(
        response.headers.get("content-type").unwrap(),
        &["text/event-stream"]
    );
    assert_eq!(
        app.dispatch(request("GET", "/fixture/events"))
            .await
            .unwrap()
            .status,
        Some(404)
    );
    app.close().await.unwrap();
}
#[tokio::test]
async fn security_hook_order_and_registration_limits() {
    let app = app().await;
    let early: Middleware = Arc::new(|request, response, next| {
        Box::pin(async move {
            if request.path == "/early" {
                MemoryHttpAdapter
                    .reply(
                        &response,
                        Some(Arc::new(HttpValue::from("early"))),
                        Some(200),
                    )
                    .unwrap();
                Ok(())
            } else {
                next().await
            }
        })
    });
    app.useMiddleware(vec![early]).unwrap();
    app.enableCsrfProtectionForLogicalRoutes(
        Default::default(),
        vec![RouteInfo::new("/fixture/hook", Some("POST"))],
    )
    .unwrap();
    app.useSecurityHeaders(&Default::default()).unwrap();
    assert!(app.useSecurityHeaders(&Default::default()).is_err());
    assert!(app.enableCsrfProtection(Default::default()).is_err());
    app.setGlobalPrefix("api");
    let early = app.dispatch(request("GET", "/early")).await.unwrap();
    assert!(!early.headers.contains_key("x-content-type-options"));
    let mut req = request("POST", "/api/fixture/hook");
    req.setHeader("Sec-Fetch-Site", "cross-site");
    let response = app.dispatch(req).await.unwrap();
    assert_eq!(response.status, Some(201));
    assert!(response.headers.contains_key("x-content-type-options"));
    app.close().await.unwrap();
}
#[tokio::test]
async fn security_cannot_be_enabled_after_init() {
    let app = app().await;
    app.init().await.unwrap();
    assert!(app.useSecurityHeaders(&Default::default()).is_err());
    assert!(app.enableCsrfProtection(Default::default()).is_err());
    app.close().await.unwrap();
}
#[derive(Default)]
struct Driver {
    events: Mutex<Vec<&'static str>>,
    config: Mutex<Option<Arc<ApplicationConfig>>>,
}
impl NativeTransport for Driver {
    fn registerListeners(
        &self,
        _: &NestApplicationContext,
        config: Arc<ApplicationConfig>,
    ) -> Result<(), String> {
        self.events.lock().unwrap().push("register");
        *self.config.lock().unwrap() = Some(config);
        Ok(())
    }
    fn start(&self, _: NestApplicationContext) -> StreamFuture {
        self.events.lock().unwrap().push("start");
        Box::pin(async { Ok(()) })
    }
    fn stop(&self) -> StreamFuture {
        self.events.lock().unwrap().push("stop");
        Box::pin(async { Ok(()) })
    }
}
#[tokio::test]
async fn hybrid_configuration_and_listener_registration() {
    let app = app().await;
    let immediate = Arc::new(Driver::default());
    let deferred = Arc::new(Driver::default());
    app.connectMicroserviceWithOptions(
        "immediate",
        immediate.clone(),
        HybridApplicationOptions::default(),
    )
    .unwrap();
    app.connectMicroserviceWithOptions(
        "deferred",
        deferred.clone(),
        HybridApplicationOptions {
            inheritAppConfig: true,
            deferInitialization: true,
        },
    )
    .unwrap();
    assert_eq!(*immediate.events.lock().unwrap(), vec!["register"]);
    assert!(deferred.events.lock().unwrap().is_empty());
    let shared = app.getApplicationContext().container().applicationConfig();
    assert!(!Arc::ptr_eq(
        immediate.config.lock().unwrap().as_ref().unwrap(),
        &shared
    ));
    app.startAllMicroservices().await.unwrap();
    assert!(Arc::ptr_eq(
        deferred.config.lock().unwrap().as_ref().unwrap(),
        &shared
    ));
    assert_eq!(*deferred.events.lock().unwrap(), vec!["register", "start"]);
    app.close().await.unwrap();
    assert_eq!(
        *deferred.events.lock().unwrap(),
        vec!["register", "start", "stop"]
    );
}
#[derive(Default)]
struct WebSocketDriver(Mutex<Vec<&'static str>>);
impl NativeWebSocketAdapter for WebSocketDriver {
    fn rejectClients(&self) -> Result<(), String> {
        self.0.lock().unwrap().push("reject");
        Ok(())
    }
    fn register(
        &self,
        _: NestApplicationContext,
        _: Arc<ApplicationConfig>,
        _: Arc<dyn AbstractHttpAdapter>,
    ) -> StreamFuture {
        self.0.lock().unwrap().push("register");
        Box::pin(async { Ok(()) })
    }
    fn acceptClients(&self) -> Result<(), String> {
        self.0.lock().unwrap().push("accept");
        Ok(())
    }
    fn close(&self) -> StreamFuture {
        self.0.lock().unwrap().push("close");
        Box::pin(async { Ok(()) })
    }
}
#[tokio::test]
async fn websocket_registration_readiness_and_close() {
    let app = app().await;
    let driver = Arc::new(WebSocketDriver::default());
    app.useWebSocketAdapter(driver.clone()).unwrap();
    app.registerWsModule().await.unwrap();
    assert_eq!(*driver.0.lock().unwrap(), vec!["reject", "register"]);
    app.init().await.unwrap();
    assert_eq!(
        *driver.0.lock().unwrap(),
        vec!["reject", "register", "accept"]
    );
    app.close().await.unwrap();
    assert_eq!(
        *driver.0.lock().unwrap(),
        vec!["reject", "register", "accept", "close"]
    );
}
#[tokio::test]
async fn manual_close_disarms_automatic_shutdown_wait() {
    let app = app().await;
    let join = app
        .enableShutdownHooks(&[ShutdownSignal::Interrupt])
        .unwrap();
    app.close().await.unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(2), join)
        .await
        .unwrap()
        .unwrap();
}
