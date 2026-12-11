#![cfg(feature = "tls")]

use nest_core::{
    Controller, Module, NestFactoryOptions, interfaces::module_definition_interface::NativeModule,
};
use nest_platform_hyper::{createHttps, rustls};
use std::{sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};
use tokio_rustls::TlsConnector;

#[derive(Default)]
struct Routes;
#[Controller]
impl Routes {
    #[Get("hello")]
    fn hello(&self) -> String {
        "hello over TLS".into()
    }
}
#[derive(Default)]
#[Module(controllers = [Routes])]
struct Root;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tls_handshake_serves_nest_routes_and_reports_https_url() {
    use rustls::pki_types::{PrivatePkcs8KeyDer, ServerName};
    let identity = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
    let certificate = identity.cert.der().clone();
    let server = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(
            vec![certificate.clone()],
            PrivatePkcs8KeyDer::from(identity.signing_key.serialize_der()).into(),
        )
        .unwrap();
    let mut roots = rustls::RootCertStore::empty();
    roots.add(certificate).unwrap();
    let client = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let app = createHttps(
        &Root::definition(),
        NestFactoryOptions::default(),
        Arc::new(server),
    )
    .await
    .unwrap();
    let addr = app.listenWithHost(0, "127.0.0.1").await.unwrap();
    assert_eq!(app.getUrl().await.unwrap(), format!("https://{addr}"));
    timeout(Duration::from_secs(5), async {
        let tcp = TcpStream::connect(addr).await.unwrap();
        let mut tls = TlsConnector::from(Arc::new(client))
            .connect(ServerName::try_from("localhost").unwrap(), tcp)
            .await
            .unwrap();
        tls.write_all(b"GET /hello HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut response = String::new();
        tls.read_to_string(&mut response).await.unwrap();
        assert!(
            response.starts_with("HTTP/1.1 200") && response.ends_with("hello over TLS"),
            "{response}"
        );
        app.close().await.unwrap();
    })
    .await
    .unwrap();
}
