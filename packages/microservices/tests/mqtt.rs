#![cfg(feature = "mqtt")]

use nest_microservices::{
    ClientMqtt, ClientProxy, MqttOptions, RpcResult, Server, ServerMqtt, Transport,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time::timeout};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires a local MQTT 5 broker at NEST_TEST_MQTT_PORT"]
async fn mqtt_delivers_wildcard_requests_and_metadata() {
    let options = MqttOptions {
        port: std::env::var("NEST_TEST_MQTT_PORT")
            .unwrap()
            .parse()
            .unwrap(),
        ..MqttOptions::default()
    };
    let server = Arc::new(Server::default());
    server.addHandler("users/+", false, |value, context| async move {
        assert_eq!(context.transport, Transport::MQTT);
        assert_eq!(context.pattern, "users/+");
        Ok(RpcResult::Value(value))
    });
    let (events, mut received) = mpsc::channel(1);
    server.addHandler("updated", true, move |value, context| {
        let events = events.clone();
        async move {
            events.send((value, context.metadata)).await.unwrap();
            Ok(RpcResult::Empty)
        }
    });
    let transport = ServerMqtt::new(server, options.clone());
    transport.listen().await.unwrap();
    let client = ClientMqtt::new(options).unwrap();
    let (first, second) = tokio::join!(
        client.send(json!("users/17"), json!("chào")),
        client.send(json!("users/23"), json!(null)),
    );
    assert_eq!(first.unwrap(), json!("chào"));
    assert_eq!(second.unwrap(), json!(null));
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
