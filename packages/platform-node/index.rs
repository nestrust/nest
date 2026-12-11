#![forbid(unsafe_code)]
#![allow(non_snake_case)]

#[path = "adapters/index.rs"]
pub mod adapters;
pub use adapters::{HyperHttpAdapter, NodeAdapter};
pub use nest_core::{HttpBoundAddress, HttpListenTarget, HttpListenerInfo, HttpServerOptions};
#[cfg(feature = "tls")]
pub use tokio_rustls::rustls;

use nest_core::{IEntryNestModule, NestApplication, NestFactory, NestFactoryOptions};
use std::sync::Arc;

pub async fn create(
    module: &IEntryNestModule,
    options: NestFactoryOptions,
) -> Result<NestApplication, String> {
    NestFactory::create(module, options, Arc::new(HyperHttpAdapter)).await
}

#[cfg(feature = "tls")]
pub async fn createHttps(
    module: &IEntryNestModule,
    options: NestFactoryOptions,
    config: Arc<rustls::ServerConfig>,
) -> Result<NestApplication, String> {
    use nest_core::adapters::http_server::NativeHttpStream;
    use tokio_rustls::TlsAcceptor;

    let app = create(module, options).await?;
    let acceptor = TlsAcceptor::from(config);
    app.getApplicationContext()
        .applicationConfig()
        .setTcpHandshake(Arc::new(move |socket| {
            let acceptor = acceptor.clone();
            Box::pin(async move {
                let secured = acceptor.accept(socket).await?;
                Ok(Box::new(secured) as Box<dyn NativeHttpStream>)
            })
        }))?;
    Ok(app)
}
