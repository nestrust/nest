#![cfg(feature = "redis")]

use nest_microservices::{
    ClientProxy, ClientRedis, RedisOptions, RpcResult, Server, ServerRedis, Transport,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time::timeout};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires a Redis broker at NEST_TEST_REDIS_URL"]
async fn redis_correlates_requests_and_dispatches_events() {
    let options = RedisOptions {
        url: std::env::var("NEST_TEST_REDIS_URL").unwrap(),
        ..RedisOptions::default()
    };
    let server = Arc::new(Server::default());
    server.addHandler("sum", false, |value, context| async move {
        assert_eq!(context.transport, Transport::REDIS);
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
    let transport = ServerRedis::new(server, options.clone());
    transport.listen().await.unwrap();
    let client = ClientRedis::new(options).unwrap();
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
