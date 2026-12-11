use std::collections::BTreeMap;

use nest::common::decorators::{Controller, Injectable, Module, Route, inject};
use nest::core::adapters::HttpAdapter;
use nest::core::{
    HandlerId, InjectionToken, ModuleId, NestFactory, ProviderFactoryKind, ProviderScope,
};
use nest::microservices::{
    ClientProxy, MicroservicePattern, PatternHandler, PatternMetadata, ReadPacket, Server,
    TcpClientProxy, TcpOptions, TcpServer, Transport, WritePacket,
};
use nest::platform_axum::{
    AxumAdapter, AxumAdapterConfig, AxumMethodDecision, CorsConfig, TowerLayerDecision,
    VersionMatcherDecision, VersioningConfig, VersioningStrategy,
};
use nest::websockets::{
    BaseWsInstance, GatewayMetadata, GatewayMetadataRegistry, GatewayNamespace, MessageHandler,
    SocketIoCompatibility, SubscribeMessageMetadata, WebSocketAdapter, WebSocketGatewayMetadata,
    WebSocketTransport,
};

struct AppModule;
struct CatsController;
struct CatsService;
struct ConfigService;
struct EventsGateway;

#[test]
fn http_app_bootstrap_collects_di_controller_and_axum_route_metadata() {
    let service_token = InjectionToken::of::<CatsService>();
    let config_token = InjectionToken::of::<ConfigService>();
    let controller_token = InjectionToken::of::<CatsController>();
    let route_handler = HandlerId::for_type::<CatsController>("find_all");

    let provider = Injectable::new()
        .metadata_for(service_token.clone())
        .with_scope(ProviderScope::Request)
        .with_factory_kind(ProviderFactoryKind::Factory)
        .with_dependency(inject(config_token.clone()));
    let controller = Controller::new("cats")
        .with_host(":account.example.com")
        .with_version("1")
        .metadata_for(controller_token.clone());
    let app_module = Module::new()
        .with_provider(provider)
        .with_controller(controller)
        .with_export(service_token.clone())
        .metadata_for(ModuleId::of::<AppModule>());

    let app = NestFactory::create(app_module).init();
    let container = app.container();

    assert_eq!(app.root_module(), &ModuleId::of::<AppModule>());
    assert!(app.is_initialized());
    assert!(container.contains_provider(&service_token));

    let registered_provider = container.metadata().provider(&service_token).unwrap();
    assert_eq!(registered_provider.scope, ProviderScope::Request);
    assert_eq!(
        registered_provider.factory_kind,
        ProviderFactoryKind::Factory
    );
    assert_eq!(registered_provider.dependencies[0].token, config_token);

    let registered_controller = container.metadata().controller(&controller_token).unwrap();
    assert_eq!(registered_controller.base_path, "cats");
    assert_eq!(
        registered_controller.host.as_deref(),
        Some(":account.example.com")
    );
    assert_eq!(registered_controller.version.as_deref(), Some("1"));

    let route = Route::get("cats")
        .with_status(200)
        .with_header("cache-control", "no-store")
        .with_version("1")
        .metadata_for(route_handler.clone());
    assert!(route_handler.belongs_to(&controller_token));

    let mut adapter = AxumAdapter::new(AxumAdapterConfig {
        cors: CorsConfig::permissive(),
        versioning: VersioningConfig {
            strategy: VersioningStrategy::Uri,
            ..VersioningConfig::default()
        },
        ..AxumAdapterConfig::default()
    });
    adapter.register_route(&route).unwrap();
    adapter.listen("127.0.0.1:0").unwrap();

    let plan = adapter.application_plan();
    assert_eq!(adapter.name(), "axum");
    assert_eq!(adapter.listen_address(), Some("127.0.0.1:0"));
    assert_eq!(plan.routes[0].method, AxumMethodDecision::Method("GET"));
    assert_eq!(plan.routes[0].path, "/v1/cats");
    assert_eq!(
        plan.routes[0].version_matcher,
        VersionMatcherDecision::UriSegment {
            segment: "v1".to_owned()
        }
    );
    assert!(matches!(plan.tower_layers[1], TowerLayerDecision::Cors(_)));
}

#[derive(Debug, Default, PartialEq, Eq)]
struct RecordingWsInstance {
    events: Vec<(String, String)>,
    closed: bool,
}

impl BaseWsInstance for RecordingWsInstance {
    fn on(&mut self, event: &str, callback_name: &str) {
        self.events
            .push((event.to_owned(), callback_name.to_owned()));
    }

    fn close(&mut self) -> Result<(), nest::websockets::WsAdapterError> {
        self.closed = true;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RecordingWsOptions {
    namespace: Option<GatewayNamespace>,
    transports: Vec<WebSocketTransport>,
}

struct RecordingWsAdapter;

impl WebSocketAdapter for RecordingWsAdapter {
    type Server = RecordingWsInstance;
    type Client = RecordingWsInstance;
    type Options = RecordingWsOptions;

    fn create(&self, _port: u16, options: Option<Self::Options>) -> Self::Server {
        let mut server = RecordingWsInstance::default();
        if let Some(options) = options {
            if let Some(GatewayNamespace::Exact(namespace)) = options.namespace {
                server.on("namespace", &namespace);
            }
            for transport in options.transports {
                let callback = match transport {
                    WebSocketTransport::Polling => "polling",
                    WebSocketTransport::WebSocket => "websocket",
                };
                server.on("transport", callback);
            }
        }
        server
    }

    fn bind_message_handlers(
        &self,
        client: &mut Self::Client,
        handlers: &[MessageHandler],
    ) -> Result<(), nest::websockets::WsAdapterError> {
        for handler in handlers {
            client.on(&handler.message, &handler.callback_name);
        }
        Ok(())
    }
}

#[test]
fn websocket_gateway_metadata_drives_adapter_binding_contract() {
    let gateway_options = GatewayMetadata::default()
        .with_namespace(GatewayNamespace::exact("/events"))
        .with_path("/socket.io")
        .with_transport(WebSocketTransport::WebSocket)
        .with_transport(WebSocketTransport::Polling)
        .allow_engine_io_3();
    let gateway = WebSocketGatewayMetadata::new(4100, gateway_options.clone());
    let subscription_id = nest::websockets::HandlerId::named("EventsGateway::on_message");
    let subscription = SubscribeMessageMetadata::new(subscription_id.clone(), "events.message");

    let mut registry = GatewayMetadataRegistry::new();
    registry.register_gateway("EventsGateway", gateway);
    registry.register_subscription(subscription);

    let registered_gateway = registry.gateway("EventsGateway").unwrap();
    assert!(registered_gateway.gateway);
    assert_eq!(registered_gateway.port, 4100);
    assert_eq!(
        registered_gateway.options.namespace,
        Some(GatewayNamespace::Exact("/events".to_owned()))
    );
    assert_eq!(
        registered_gateway.options.path.as_deref(),
        Some("/socket.io")
    );
    assert_eq!(
        registered_gateway.options.socket_io_compatibility,
        SocketIoCompatibility::AllowEngineIo3
    );
    assert_eq!(
        registry.subscription(&subscription_id).unwrap().message,
        "events.message"
    );

    let adapter = RecordingWsAdapter;
    let mut server = adapter.create(
        registered_gateway.port,
        Some(RecordingWsOptions {
            namespace: registered_gateway.options.namespace.clone(),
            transports: registered_gateway.options.transports.clone(),
        }),
    );
    let mut client = RecordingWsInstance::default();

    adapter.bind_client_connect(&mut server, "EventsGateway::handle_connection");
    adapter
        .bind_message_handlers(
            &mut client,
            &[MessageHandler::new(
                registry
                    .subscription(&subscription_id)
                    .unwrap()
                    .message
                    .clone(),
                subscription_id.as_str(),
            )],
        )
        .unwrap();
    adapter.close(&mut server).unwrap();

    assert_eq!(
        server.events,
        vec![
            ("namespace".to_owned(), "/events".to_owned()),
            ("transport".to_owned(), "websocket".to_owned()),
            ("transport".to_owned(), "polling".to_owned()),
            (
                "connection".to_owned(),
                "EventsGateway::handle_connection".to_owned()
            ),
        ]
    );
    assert!(server.closed);
    assert_eq!(
        client.events,
        vec![(
            "events.message".to_owned(),
            "EventsGateway::on_message".to_owned()
        )]
    );
}

#[test]
fn tcp_microservice_pattern_server_and_client_contracts_work_together() {
    let _gateway_token = InjectionToken::of::<EventsGateway>();
    let mut object_pattern = BTreeMap::new();
    object_pattern.insert("cmd".to_owned(), MicroservicePattern::from("sum"));
    object_pattern.insert("version".to_owned(), MicroservicePattern::from(1_i64));
    let pattern = MicroservicePattern::Object(object_pattern);
    let metadata = PatternMetadata::message(pattern.clone())
        .with_transport(Transport::Tcp)
        .with_extra("role", "calculator");

    assert_eq!(
        metadata.pattern.as_route_key(),
        "{\"cmd\":\"sum\",\"version\":1}"
    );
    assert_eq!(metadata.handler_type, PatternHandler::Message);
    assert_eq!(metadata.transport, Some(Transport::Tcp));
    assert_eq!(metadata.extras.get("role"), Some(&"calculator".to_owned()));

    let options = TcpOptions::new("127.0.0.1", 4101).with_retry(2, 25);
    let mut server = TcpServer::new(options.clone());
    server.add_handler(
        metadata.pattern.clone(),
        Box::new(|packet: ReadPacket<String>| {
            let total = packet
                .data
                .split(',')
                .map(|part| part.parse::<i32>().unwrap())
                .sum::<i32>();
            WritePacket::response(total.to_string()).with_id(
                packet
                    .id
                    .as_ref()
                    .map_or_else(|| "reply".to_owned(), |id| id.as_str().to_owned()),
            )
        }),
    );

    server.listen().unwrap();
    let response = server
        .handle(ReadPacket::new(pattern.clone(), "2,3,5".to_owned()).with_id("req-1"))
        .unwrap();

    assert_eq!(server.options, options);
    assert!(server.state().is_listening());
    assert_eq!(response.response, Some("10".to_owned()));
    assert_eq!(response.id.unwrap().as_str(), "req-1");
    assert_eq!(server.serialize("payload"), "payload");
    assert_eq!(server.deserialize("payload"), "payload");

    let mut client = TcpClientProxy::new(TcpOptions::new("127.0.0.1", 4101));
    assert!(
        client
            .send(ReadPacket::new(pattern.clone(), "1,1".to_owned()))
            .is_err()
    );
    client.connect().unwrap();

    let ack = client
        .send(ReadPacket::new(pattern.clone(), "1,1".to_owned()).with_id("client-1"))
        .unwrap();
    client
        .emit(ReadPacket::new(pattern, "fire-and-forget".to_owned()))
        .unwrap();
    client.close().unwrap();
    server.close().unwrap();

    assert_eq!(ack.response, Some("ack".to_owned()));
    assert!(!server.state().is_listening());
}
