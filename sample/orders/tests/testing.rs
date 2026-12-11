use nest_core::injector::instance_wrapper::InjectionToken;
use nest_orders_demo::{
    api::{self, OrderEvents},
    domain::{CreateOrder, InventoryRequest, Reservation},
    storage::InventoryStore,
    transport::InventoryClient,
};
use nest_testing::{Test, TestingModuleOptions};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};

async fn order_over_http(address: SocketAddr) -> Reservation {
    let body = r#"{"order_id":"testing-order","sku":"DESK","quantity":2}"#;
    let request = format!(
        "POST /inventory/orders HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    timeout(Duration::from_secs(4), async {
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        assert!(headers.starts_with("HTTP/1.1 201"), "{response}");
        serde_json::from_str(body).unwrap()
    })
    .await
    .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn testing_module_replaces_the_inventory_used_by_the_public_http_route() {
    let original = InventoryStore::open(":memory:".into()).await.unwrap();
    original
        .call(InventoryRequest::Reserve(CreateOrder {
            order_id: "seed-original".into(),
            sku: "DESK".into(),
            quantity: 4,
        }))
        .await
        .unwrap();
    let replacement = InventoryStore::open(":memory:".into()).await.unwrap();
    let module = api::definition(InventoryClient::Local(original), None);
    let testing = Test::createTestingModule(module)
        .overrideProvider(InjectionToken::of::<InventoryClient>())
        .useValue(Arc::new(InventoryClient::Local(replacement)))
        .useMocker(Arc::new(|token| {
            (token == &InjectionToken::of::<OrderEvents>())
                .then(|| Arc::new(OrderEvents::default()) as _)
        }))
        .compile(TestingModuleOptions::default())
        .await
        .unwrap();
    let application = testing.createNestApplication();
    let address = application.listenWithHost(0, "127.0.0.1").await.unwrap();
    let order = order_over_http(address).await;
    assert_eq!(order.order_id, "testing-order");
    assert_eq!(order.remaining, 3);
    application.close().await.unwrap();
}
