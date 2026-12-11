use futures_util::{SinkExt, StreamExt};
use nest_core::{Controller, Module, interfaces::module_definition_interface::NativeModule};
use nest_platform_ws::{WsAdapter, WsAdapterOptions};
use nest_testing::{Test, TestingModuleOptions};
use nest_websockets::{Gateway, GatewayReply, WebSocketsController, WsResponse};
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[derive(Default)]
struct Routes;
#[Controller]
impl Routes {
    #[Get("health")]
    fn health(&self) -> String {
        "healthy".into()
    }
}
#[derive(Default)]
#[Module(controllers = [Routes])]
struct Root;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn shares_http_listener_and_dispatches_websocket_events() {
    let disconnects = Arc::new(AtomicUsize::new(0));
    let gateways = Arc::new(WebSocketsController::default());
    gateways
        .registerGateway(
            Gateway::new("/")
                .subscribeMessage("echo", |value, _| async move {
                    Ok(GatewayReply::Event(WsResponse {
                        event: "reply".into(),
                        data: value,
                    }))
                })
                .onDisconnect({
                    let disconnects = disconnects.clone();
                    move |_| {
                        disconnects.fetch_add(1, Ordering::Relaxed);
                        async { Ok(()) }
                    }
                }),
        )
        .unwrap();
    let app = Test::createTestingModule(Root::definition())
        .compile(TestingModuleOptions::default())
        .await
        .unwrap()
        .createNestApplication();
    app.useWebSocketAdapter(Arc::new(WsAdapter::new(
        gateways,
        WsAdapterOptions::default(),
    )))
    .unwrap();
    let addr = app.listenWithHost(0, "127.0.0.1").await.unwrap();
    timeout(Duration::from_secs(5), async {
        let mut tcp = TcpStream::connect(addr).await.unwrap();
        tcp.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut response = String::new();
        tcp.read_to_string(&mut response).await.unwrap();
        assert!(
            response.starts_with("HTTP/1.1 200") && response.ends_with("healthy"),
            "{response}"
        );
        let (mut socket, _) = connect_async(format!("ws://{addr}/ws")).await.unwrap();
        socket
            .send(Message::text(r#"{"event":"echo","data":"chào"}"#))
            .await
            .unwrap();
        let text = socket.next().await.unwrap().unwrap().into_text().unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&text).unwrap(),
            json!({"event":"reply","data":"chào"})
        );
        socket.close(None).await.unwrap();
        app.close().await.unwrap();
    })
    .await
    .unwrap();
    assert_eq!(disconnects.load(Ordering::Relaxed), 1);
}
