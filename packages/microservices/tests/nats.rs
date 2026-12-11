#![cfg(feature = "nats")]

use nest_microservices::{
    ClientNats, ClientProxy, NatsOptions, RpcResult, Server, ServerNats, Transport,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time::timeout};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires a NATS broker at NEST_TEST_NATS_URL"]
async fn nats_uses_distinct_inboxes_and_native_metadata_headers() {
    let options = NatsOptions {
        servers: vec![
            std::env::var("NEST_TEST_NATS_URL")
                .unwrap()
                .parse()
                .unwrap(),
        ],
        queue: Some("nest-rust-test".into()),
        ..NatsOptions::default()
    };
    let server = Arc::new(Server::default());
    server.addHandler("sum", false, |value, context| async move {
        assert_eq!(context.transport, Transport::NATS);
        if value["delay"] == 1 {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Ok(RpcResult::Value(value["output"].clone()))
    });
    let (events, mut received) = mpsc::channel(1);
    server.addHandler("updated", true, move |value, context| {
        let events = events.clone();
        async move {
            events.send((value, context.metadata)).await.unwrap();
            Ok(RpcResult::Empty)
        }
    });
    let transport = ServerNats::new(server, options.clone());
    transport.listen().await.unwrap();
    let client = ClientNats::new(options).unwrap();
    let fast = client.send(json!("sum"), json!({"delay":0, "output": "chào"}));
    let slow = client.send(json!("sum"), json!({"delay":1, "output": null}));
    let (slow, fast) = tokio::join!(slow, fast);
    assert_eq!(slow.unwrap(), json!(null));
    assert_eq!(fast.unwrap(), json!("chào"));
    client
        .emit(
            json!("updated"),
            json!(17),
            [("trace".into(), "abc".into())].into(),
        )
        .await
        .unwrap();
    let (event, metadata) = timeout(Duration::from_secs(3), received.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(event, json!(17));
    assert_eq!(metadata.get("trace").unwrap(), "abc");
    client.close().await.unwrap();
    transport.close().await.unwrap();
}
