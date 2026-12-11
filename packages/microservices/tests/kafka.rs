#![cfg(feature = "kafka")]

use nest_microservices::{
    ClientKafka, ClientProxy, KafkaOptions, RpcResult, Server, ServerKafka, Transport,
};
use rdkafka::{
    ClientConfig,
    admin::{AdminClient, AdminOptions, NewTopic, TopicReplication},
    client::DefaultClientContext,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time::timeout};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires a Kafka broker at NEST_TEST_KAFKA_BROKERS"]
async fn kafka_publishes_replies_and_preserves_headers() {
    let options = KafkaOptions {
        brokers: std::env::var("NEST_TEST_KAFKA_BROKERS").unwrap(),
        groupId: uuid::Uuid::new_v4().simple().to_string(),
        timeout: Duration::from_secs(20),
        ..KafkaOptions::default()
    };
    let admin: AdminClient<DefaultClientContext> = ClientConfig::new()
        .set("bootstrap.servers", &options.brokers)
        .create()
        .unwrap();
    let request = format!("sum-{}", options.groupId);
    let reply = format!("{request}.reply");
    let event = format!("event-{}", options.groupId);
    let topics = [
        NewTopic::new(&request, 1, TopicReplication::Fixed(1)),
        NewTopic::new(&reply, 1, TopicReplication::Fixed(1)),
        NewTopic::new(&event, 1, TopicReplication::Fixed(1)),
    ];
    for topic in admin
        .create_topics(
            &topics,
            &AdminOptions::new().request_timeout(Some(Duration::from_secs(8))),
        )
        .await
        .unwrap()
    {
        topic.unwrap();
    }
    let server = Arc::new(Server::default());
    server.addHandler(request.as_str(), false, |value, context| async move {
        assert_eq!(context.transport, Transport::KAFKA);
        Ok(RpcResult::Value(value))
    });
    let (events, mut received) = mpsc::channel(1);
    server.addHandler(event.as_str(), true, move |value, context| {
        let events = events.clone();
        async move {
            events.send((value, context.metadata)).await.unwrap();
            Ok(RpcResult::Empty)
        }
    });
    let transport = ServerKafka::new(server, options.clone());
    transport.listen().await.unwrap();
    let client = ClientKafka::new(options).unwrap();
    let (first, second) = tokio::join!(
        client.send(json!(request), json!({"unicode":"chào"})),
        client.send(json!(request), json!(null))
    );
    assert_eq!(first.unwrap(), json!({"unicode":"chào"}));
    assert_eq!(second.unwrap(), json!(null));
    client
        .emit(
            json!(event),
            json!(17),
            [("trace".into(), "abc".into())].into(),
        )
        .await
        .unwrap();
    let (event, metadata) = timeout(Duration::from_secs(5), received.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(event, json!(17));
    assert_eq!(metadata.get("trace").unwrap(), "abc");
    client.close().await.unwrap();
    transport.close().await.unwrap();
}
