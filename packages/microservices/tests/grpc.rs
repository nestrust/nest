#![cfg(feature = "grpc")]

use nest_microservices::{ClientGrpc, GrpcOptions, ServerGrpc};
use std::{
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};
use tokio::time::timeout;
use tonic::{service::Routes, transport::Endpoint};
use tonic_health::{
    ServingStatus,
    pb::{HealthCheckRequest, health_client::HealthClient},
};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn serves_a_protobuf_service_over_http2() {
    let (reporter, health) = tonic_health::server::health_reporter();
    reporter
        .set_service_status("fixture", ServingStatus::Serving)
        .await;
    let mut routes = Routes::builder();
    routes.add_service(health);
    let server = ServerGrpc::new(
        routes.routes(),
        GrpcOptions {
            address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
            ..GrpcOptions::default()
        },
    );
    let address = server.listen().await.unwrap();
    let endpoint = Endpoint::from_shared(format!("http://{address}")).unwrap();
    let client = ClientGrpc::new(endpoint);
    timeout(Duration::from_secs(5), async {
        let mut health = client.getService(HealthClient::new).await.unwrap();
        let status = health
            .check(HealthCheckRequest {
                service: "fixture".into(),
            })
            .await
            .unwrap()
            .into_inner();
        assert_eq!(status.status, 1);
        client.close().await;
        server.close().await.unwrap();
    })
    .await
    .unwrap();
}
