//! Regression cases for the Core upstream migration.
#![allow(non_snake_case)]
use nest_core::adapters::{HttpRequest, HttpValue, MemoryHttpAdapter, StreamFuture};
use nest_core::injector::instance_wrapper::{InjectionToken, Instance};
use nest_core::interceptors::interceptors_consumer::{
    CallHandler, InterceptorsConsumer, NestInterceptor,
};
use nest_core::interfaces::module_definition_interface::{
    ModuleDefinition, NativeModule, NativeProvider,
};
use nest_core::services::reflector_service::MetadataValue;
use nest_core::{
    Controller, Injectable, Module, NativeResultStream, NativeTransport, NestApplicationContext,
    NestFactory, NestFactoryOptions,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

struct Config(u32);
fn configToken() -> InjectionToken {
    InjectionToken::named("config-expression")
}
fn configProvider() -> NativeProvider {
    NativeProvider::value(configToken(), "config", Arc::new(Config(42)))
}
struct Service(Arc<Config>);
#[Injectable]
impl Service {
    #[Inject]
    fn new(#[Inject(token = configToken())] config: Arc<Config>) -> Self {
        Self(config)
    }
}
#[derive(Default)]
struct Events;
#[Controller("events")]
impl Events {
    #[Sse("early")]
    fn early(&self) -> NativeResultStream {
        NativeResultStream::new(futures_util::stream::iter([Err::<Instance, String>(
            "private-early-error".into(),
        )]))
    }
    #[Sse("late")]
    fn late(&self) -> NativeResultStream {
        NativeResultStream::new(futures_util::stream::iter([
            Ok(Arc::new(HttpValue::from("first")) as Instance),
            Err("private-late-error".into()),
        ]))
    }
    #[Sse("object")]
    #[Header("Content-Type", "text/plain")]
    #[Header("X-Migration", "v12")]
    #[HttpCode(202)]
    fn object(&self) -> NativeResultStream {
        let event = HttpValue::Object(
            [
                ("type".into(), HttpValue::from("notice")),
                ("id".into(), HttpValue::Integer(0)),
                ("retry".into(), HttpValue::Integer(0)),
                ("comment".into(), HttpValue::from("alive")),
                ("data".into(), HttpValue::from("first\r\nsecond")),
            ]
            .into_iter()
            .collect(),
        );
        NativeResultStream::fromValues([Arc::new(event) as Instance])
    }
    #[Sse("empty")]
    fn empty(&self) -> NativeResultStream {
        NativeResultStream::fromValues([])
    }
    #[Get("ping")]
    fn ping(&self) -> String {
        "pong".to_owned()
    }
}
#[Module(providers = [Service], custom_providers = [configProvider()], controllers = [Events])]
#[SetMetadata("kind", MetadataValue::String("root".into()))]
#[derive(Default)]
struct Root;

#[tokio::test]
async fn module_metadata_and_token_expression_reach_di() {
    let ModuleDefinition::Static(metadata) = Root::definition() else {
        panic!("expected static module");
    };
    assert!(metadata.module.metadata.iter().any(|entry| entry.key == "kind" && entry.value == MetadataValue::String("root".into())));
    let app =
        NestFactory::createApplicationContext(&Root::definition(), NestFactoryOptions::default())
            .await
            .unwrap();
    let value = app
        .get(&InjectionToken::of::<Service>(), None)
        .unwrap()
        .one()
        .unwrap();
    assert_eq!(value.downcast::<Service>().unwrap().0.0, 42);
    app.close(None).await.unwrap();
}
#[tokio::test]
async fn deferred_interceptor_continuation_and_recovery() {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let handler: CallHandler = Arc::new(move || {
        seen.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Ok(Arc::new(HttpValue::from("value")) as Instance) })
    });
    let lazy: NestInterceptor = Arc::new(|_, next| {
        Box::pin(async move { Ok(Arc::new(NativeResultStream::defer(next)) as Instance) })
    });
    let result = InterceptorsConsumer
        .intercept(vec![lazy], vec![], None, None, handler, Some("http"))
        .await
        .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let last = result
        .downcast_ref::<NativeResultStream>()
        .unwrap()
        .lastValue()
        .await
        .unwrap();
    assert_eq!(
        last.downcast_ref::<HttpValue>(),
        Some(&HttpValue::from("value"))
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let failed = NativeResultStream::new(futures_util::stream::iter([Err::<Instance, String>(
        "recover".into(),
    )]));
    let recovered = failed
        .recover(|_| {
            Ok(NativeResultStream::fromValues([
                Arc::new(HttpValue::from("fallback")) as Instance,
            ]))
        })
        .unwrap();
    let value = recovered.lastValue().await.unwrap();
    assert_eq!(
        value.downcast_ref::<HttpValue>(),
        Some(&HttpValue::from("fallback"))
    );
}
#[tokio::test]
async fn sse_errors_before_and_after_headers() {
    let app = NestFactory::create(
        &Root::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    let early = app
        .dispatch(HttpRequest::new("GET", "/events/early"))
        .await
        .unwrap();
    assert_eq!(early.status, Some(500));
    let late = app
        .dispatch(HttpRequest::new("GET", "/events/late"))
        .await
        .unwrap();
    assert_eq!(late.status, Some(200));
    let body = late.body.unwrap();
    let HttpValue::Bytes(bytes) = body.downcast_ref::<HttpValue>().unwrap() else {
        panic!("expected bytes");
    };
    let text = std::str::from_utf8(bytes).unwrap();
    assert!(text.contains("data: first"));
    assert!(text.contains("event: error"));
    assert!(!text.contains("private-late-error"));
    app.close().await.unwrap();
}

#[tokio::test]
async fn sse_commits_initial_newline_and_serializes_event_objects() {
    let app = NestFactory::create(
        &Root::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    let event = app
        .dispatch(HttpRequest::new("GET", "/events/object"))
        .await
        .unwrap();
    assert_eq!(event.status, Some(202));
    assert_eq!(event.headers["content-type"], ["text/event-stream"]);
    assert_eq!(event.headers["x-migration"], ["v12"]);
    assert_eq!(
        event.body.unwrap().downcast_ref::<HttpValue>(),
        Some(&HttpValue::Bytes(
            b"\nevent: notice\nid: 0\nretry: 0\n: alive\ndata: first\ndata: second\n\n".to_vec(),
        )),
    );
    let empty = app
        .dispatch(HttpRequest::new("GET", "/events/empty"))
        .await
        .unwrap();
    assert_eq!(empty.status, Some(200));
    assert_eq!(empty.headers["content-type"], ["text/event-stream"]);
    assert_eq!(
        empty.body.unwrap().downcast_ref::<HttpValue>(),
        Some(&HttpValue::Bytes(b"\n".to_vec())),
    );
    app.close().await.unwrap();
}
struct Driver(Arc<tokio::sync::Barrier>);
impl NativeTransport for Driver {
    fn start(&self, _: NestApplicationContext) -> StreamFuture {
        let barrier = self.0.clone();
        Box::pin(async move {
            barrier.wait().await;
            Ok(())
        })
    }
    fn stop(&self) -> StreamFuture {
        Box::pin(async { Ok(()) })
    }
}
#[tokio::test]
async fn hybrid_starts_concurrently_without_initializing_http() {
    let app = NestFactory::create(
        &Root::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    let barrier = Arc::new(tokio::sync::Barrier::new(2));
    app.connectMicroserviceWithOptions("a", Arc::new(Driver(barrier.clone())), Default::default())
        .unwrap();
    app.connectMicroserviceWithOptions("b", Arc::new(Driver(barrier)), Default::default())
        .unwrap();
    tokio::time::timeout(
        std::time::Duration::from_secs(2),
        app.startAllMicroservices(),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(!app.getApplicationContext().isInitialized());
    app.close().await.unwrap();
}
#[cfg(unix)]
#[tokio::test]
async fn native_ipc_serves_http_and_removes_owned_socket() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).unwrap();
    let directory = std::env::temp_dir().join(format!("nest-ipc-{:x}", u64::from_le_bytes(random)));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("http.sock");
    let app = NestFactory::create(
        &Root::definition(),
        NestFactoryOptions::default(),
        Arc::new(nest_core::HyperHttpAdapter),
    )
    .await
    .unwrap();
    let address = app
        .listenTarget(nest_core::HttpListenTarget::Ipc(
            path.to_string_lossy().into_owned(),
        ))
        .await
        .unwrap();
    assert!(matches!(
        address.address,
        nest_core::HttpBoundAddress::Ipc(_)
    ));
    let mut client = tokio::net::UnixStream::connect(&path).await.unwrap();
    client
        .write_all(b"GET /events/ping HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut bytes = vec![];
    tokio::time::timeout(
        std::time::Duration::from_secs(3),
        client.read_to_end(&mut bytes),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("pong"));
    app.close().await.unwrap();
    assert!(!path.exists());
    std::fs::remove_dir(directory).unwrap();
}
