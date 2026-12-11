use nest_microservices::{
    ClientProxy, ClientTCP, ClientTcpOptions, PacketMetadata, RpcResult, ServerTCP, TcpOptions,
};
use serde_json::json;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use tokio::sync::Notify;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tcp_correlates_concurrent_requests_and_retains_unicode_metadata() {
    let server = ServerTCP::new(TcpOptions {
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        ..Default::default()
    });
    let started = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let (signal, wait) = (started.clone(), release.clone());
    server.server().addHandler("slow", false, move |data, _| {
        let (signal, wait) = (signal.clone(), wait.clone());
        async move {
            signal.notify_one();
            wait.notified().await;
            Ok(RpcResult::Value(data))
        }
    });
    server.server().addHandler(
        json!({"operation":"fast","version":1}),
        false,
        |value, context| async move {
            Ok(RpcResult::Value(json!([
                value,
                context.getMetadata()["trace"]
            ])))
        },
    );
    let address = server.listen().await.unwrap();
    let client = ClientTCP::new(address, ClientTcpOptions::default());
    let slow = tokio::spawn({
        let client = client.clone();
        async move { client.send("slow".into(), json!("🙂")).await.unwrap() }
    });
    started.notified().await;
    let mut fast = client
        .request(
            json!({"version":1,"operation":"fast"}),
            json!("Tiếng Việt 🌍"),
            PacketMetadata::from([("trace".into(), "a".into())]),
        )
        .await
        .unwrap();
    use futures_util::StreamExt;
    assert_eq!(
        fast.next().await.unwrap().unwrap(),
        json!(["Tiếng Việt 🌍", "a"])
    );
    release.notify_one();
    assert_eq!(slow.await.unwrap(), json!("🙂"));
    client.close().await.unwrap();
    server.close().await.unwrap();
}

#[tokio::test]
async fn tcp_preserves_null_responses_and_missing_handler_errors() {
    let server = ServerTCP::new(TcpOptions {
        address: (Ipv4Addr::LOCALHOST, 0).into(),
        ..Default::default()
    });
    server
        .server()
        .addHandler("null", false, |value, _| async move {
            Ok(RpcResult::Value(value))
        });
    let client = ClientTCP::new(server.listen().await.unwrap(), ClientTcpOptions::default());
    assert_eq!(
        client.send("null".into(), json!(null)).await.unwrap(),
        json!(null)
    );
    assert!(client.send("unknown".into(), json!(null)).await.is_err());
    client.close().await.unwrap();
    server.close().await.unwrap();
}
