use futures_util::{SinkExt, StreamExt};
use nest_core::{Module, interfaces::module_definition_interface::NativeModule};
use nest_platform_socket_io::{IoAdapter, IoAdapterOptions};
use nest_testing::{Test, TestingModuleOptions};
use nest_websockets::{Gateway, GatewayReply, WebSocketsController, WsResponse};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
};
use tokio_tungstenite::{WebSocketStream, connect_async, tungstenite::Message};

#[derive(Default)]
#[Module]
struct Root;

async fn engine_packet<S: AsyncRead + AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
) -> String {
    loop {
        let packet = socket.next().await.unwrap().unwrap().into_text().unwrap();
        if packet == "2" {
            socket.send(Message::text("3")).await.unwrap();
        } else {
            return packet.to_string();
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn routes_engine_io_frames_and_acknowledgements() {
    let gateways = Arc::new(WebSocketsController::default());
    gateways
        .registerGateway(
            Gateway::new("/")
                .subscribeMessage(
                    "echo",
                    |value, _| async move { Ok(GatewayReply::Value(value)) },
                )
                .subscribeMessage("publish", |value, _| async move {
                    Ok(GatewayReply::Event(WsResponse {
                        event: "published".into(),
                        data: value,
                    }))
                }),
        )
        .unwrap();
    let app = Test::createTestingModule(Root::definition())
        .compile(TestingModuleOptions::default())
        .await
        .unwrap()
        .createNestApplication();
    app.useWebSocketAdapter(Arc::new(IoAdapter::new(
        gateways,
        IoAdapterOptions::default(),
    )))
    .unwrap();
    let addr = app.listenWithHost(0, "127.0.0.1").await.unwrap();
    timeout(Duration::from_secs(5), async {
        let (mut socket, _) =
            connect_async(format!("ws://{addr}/socket.io/?EIO=4&transport=websocket"))
                .await
                .unwrap();
        assert!(engine_packet(&mut socket).await.starts_with("0{"));
        socket.send(Message::text("40")).await.unwrap();
        assert!(engine_packet(&mut socket).await.starts_with("40{"));
        socket
            .send(Message::text(r#"421["echo",{"sample":"chào"}]"#))
            .await
            .unwrap();
        assert_eq!(
            engine_packet(&mut socket).await,
            r#"431[{"sample":"chào"}]"#
        );
        socket
            .send(Message::text(r#"42["publish",17]"#))
            .await
            .unwrap();
        let event = engine_packet(&mut socket).await;
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&event[2..]).unwrap(),
            json!(["published", 17])
        );
        socket.close(None).await.unwrap();
        app.close().await.unwrap();
    })
    .await
    .unwrap();
}
