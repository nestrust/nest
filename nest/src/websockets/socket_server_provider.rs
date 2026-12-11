//! Source: nestjs-upstream/packages/websockets/socket-server-provider.ts.

use std::fmt;

use crate::websockets::adapters::{BaseWsInstance, WebSocketAdapter, WsAdapterError};
use crate::websockets::factories::server_and_event_streams_factory::ServerAndEventStreamsFactory;
use crate::websockets::interfaces::gateway_metadata_interface::{
    GatewayMetadata, GatewayNamespace,
};
use crate::websockets::interfaces::server_and_event_streams_host_interface::ServerAndEventStreamsHost;
use crate::websockets::sockets_container::{SocketContainerOptions, SocketsContainer};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketServerConfig {
    pub port: u16,
    pub path: Option<String>,
    pub namespace: Option<GatewayNamespace>,
}

impl SocketServerConfig {
    pub fn root(port: u16, options: &GatewayMetadata) -> Self {
        Self {
            port,
            path: options.path.clone(),
            namespace: None,
        }
    }

    pub fn namespaced(port: u16, options: &GatewayMetadata) -> Self {
        Self {
            port,
            path: options.path.clone(),
            namespace: options.namespace.clone(),
        }
    }
}

impl SocketContainerOptions for SocketServerConfig {
    fn socket_container_token(&self) -> String {
        let namespace = match &self.namespace {
            Some(GatewayNamespace::Exact(value)) => format!("exact:{value}"),
            Some(GatewayNamespace::Pattern(value)) => format!("pattern:{value}"),
            None => "none".to_owned(),
        };

        format!(
            "port={};path={};namespace={namespace}",
            self.port,
            self.path.as_deref().unwrap_or("none")
        )
    }
}

pub trait SocketServerAdapter {
    type Server: Clone + fmt::Debug;

    fn create_socket_server(&self, port: u16, options: GatewayMetadata) -> Self::Server;
}

impl<T> SocketServerAdapter for T
where
    T: WebSocketAdapter<Options = GatewayMetadata>,
    T::Server: Clone + fmt::Debug,
{
    type Server = T::Server;

    fn create_socket_server(&self, port: u16, options: GatewayMetadata) -> Self::Server {
        self.create(port, Some(options))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketServerProvider<A>
where
    A: SocketServerAdapter,
    A::Server: fmt::Debug,
{
    sockets_container: SocketsContainer<A::Server, SocketServerConfig>,
    adapter: A,
}

impl<A> SocketServerProvider<A>
where
    A: SocketServerAdapter,
    A::Server: fmt::Debug,
{
    pub fn new(adapter: A) -> Self {
        Self {
            sockets_container: SocketsContainer::new(),
            adapter,
        }
    }

    pub fn sockets_container(&self) -> &SocketsContainer<A::Server, SocketServerConfig> {
        &self.sockets_container
    }

    pub fn sockets_container_mut(
        &mut self,
    ) -> &mut SocketsContainer<A::Server, SocketServerConfig> {
        &mut self.sockets_container
    }

    pub fn adapter(&self) -> &A {
        &self.adapter
    }

    pub fn scan_for_socket_server(
        &mut self,
        options: GatewayMetadata,
        port: u16,
    ) -> ServerAndEventStreamsHost<A::Server> {
        let root_config = SocketServerConfig::root(port, &options);
        if let Some(server_and_streams_host) =
            self.sockets_container.get_one_by_config(&root_config)
        {
            if options.namespace.is_some() {
                return self.decorate_with_namespace(
                    options,
                    port,
                    server_and_streams_host.server.clone(),
                );
            }
            return server_and_streams_host.clone();
        }

        self.create_socket_server(options, port)
    }

    pub fn create_socket_server(
        &mut self,
        options: GatewayMetadata,
        port: u16,
    ) -> ServerAndEventStreamsHost<A::Server> {
        let mut partial_options = options.clone();
        partial_options.namespace = None;
        let io_server = self.adapter.create_socket_server(port, partial_options);
        let server_and_event_streams_host = ServerAndEventStreamsFactory::create(io_server.clone());

        self.sockets_container.add_one(
            &SocketServerConfig::root(port, &options),
            server_and_event_streams_host.clone(),
        );

        if options.namespace.is_none() {
            return server_and_event_streams_host;
        }

        self.decorate_with_namespace(options, port, io_server)
    }

    pub fn decorate_with_namespace(
        &mut self,
        options: GatewayMetadata,
        port: u16,
        target_server: A::Server,
    ) -> ServerAndEventStreamsHost<A::Server> {
        let namespace_server = self.get_server_of_namespace(options.clone(), port, target_server);
        let server_and_event_streams_host = ServerAndEventStreamsFactory::create(namespace_server);
        self.sockets_container.add_one(
            &SocketServerConfig::namespaced(port, &options),
            server_and_event_streams_host.clone(),
        );
        server_and_event_streams_host
    }

    pub fn get_server_of_namespace(
        &self,
        mut options: GatewayMetadata,
        port: u16,
        server: A::Server,
    ) -> A::Server {
        options.namespace = options.namespace.map(validate_namespace);
        options.server = Some(format!("{server:?}"));
        self.adapter.create_socket_server(port, options)
    }
}

impl<A> SocketServerProvider<A>
where
    A: SocketServerAdapter
        + WebSocketAdapter<Server = <A as SocketServerAdapter>::Server, Options = GatewayMetadata>,
    <A as SocketServerAdapter>::Server: BaseWsInstance + Clone + fmt::Debug,
{
    pub fn close_all(&mut self) -> Result<(), WsAdapterError> {
        for host in self.sockets_container.get_all_mut().values_mut() {
            self.adapter.close(&mut host.server)?;
        }

        self.adapter.dispose()?;
        self.sockets_container.clear();
        Ok(())
    }
}

fn validate_namespace(namespace: GatewayNamespace) -> GatewayNamespace {
    match namespace {
        GatewayNamespace::Exact(value) if !value.starts_with('/') => {
            GatewayNamespace::Exact(format!("/{value}"))
        }
        namespace => namespace,
    }
}
