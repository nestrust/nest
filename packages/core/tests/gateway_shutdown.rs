use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use nest_core::{
    AbstractHttpAdapter, ApplicationConfig, HttpServerOptions, Module, NativeWebSocketAdapter,
    NestApplicationContext, NestFactory, NestFactoryOptions,
    adapters::{
        StreamFuture,
        http_services::{HttpService, HttpServiceMount},
    },
    interfaces::module_definition_interface::NativeModule,
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::Notify,
    time::timeout,
};

#[derive(Default)]
#[Module]
struct Root;

#[derive(Default)]
struct PollingGateway {
    request_started: Arc<Notify>,
    release_request: Arc<Notify>,
    mount: Mutex<Option<HttpServiceMount>>,
}

impl NativeWebSocketAdapter for PollingGateway {
    fn rejectClients(&self) -> Result<(), String> {
        Ok(())
    }

    fn acceptClients(&self) -> Result<(), String> {
        Ok(())
    }

    fn register(
        &self,
        _: NestApplicationContext,
        config: Arc<ApplicationConfig>,
        _: Arc<dyn AbstractHttpAdapter>,
    ) -> StreamFuture {
        let started = self.request_started.clone();
        let release = self.release_request.clone();
        let service: HttpService = Arc::new(move |_| {
            let (started, release) = (started.clone(), release.clone());
            Box::pin(async move {
                started.notify_one();
                release.notified().await;
                let body = Full::new(Bytes::from_static(b"poll closed"))
                    .map_err(|never| match never {})
                    .boxed_unsync();
                hyper::Response::new(body)
            })
        });
        let result = config.mountHttpService("/poll", service).map(|mount| {
            *self.mount.lock().unwrap() = Some(mount);
        });
        Box::pin(async move { result })
    }

    fn close(&self) -> StreamFuture {
        self.mount.lock().unwrap().take();
        self.release_request.notify_one();
        Box::pin(async { Ok(()) })
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closing_gateway_releases_pending_http_request_before_drain_finishes() {
    let application = NestFactory::createHttp(&Root::definition(), NestFactoryOptions::default())
        .await
        .unwrap();
    let gateway = Arc::new(PollingGateway::default());
    application.useWebSocketAdapter(gateway.clone()).unwrap();
    let address = application
        .listenWithOptions(
            0,
            "127.0.0.1",
            HttpServerOptions {
                shutdownTimeout: Duration::from_millis(500),
                ..HttpServerOptions::default()
            },
        )
        .await
        .unwrap();
    timeout(Duration::from_secs(5), async {
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream
            .write_all(b"GET /poll HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        gateway.request_started.notified().await;
        let mut response = String::new();
        let (closed, received) =
            tokio::join!(application.close(), stream.read_to_string(&mut response));
        closed.unwrap();
        received.unwrap();
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        assert!(response.ends_with("poll closed"), "{response}");
    })
    .await
    .unwrap();
}
