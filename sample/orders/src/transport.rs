use crate::{
    domain::{CreateOrder, InventoryReply, InventoryRequest, Problem, Reservation, Stock},
    storage::InventoryStore,
};
use nest_core::NativeTransport;
use nest_microservices::{
    ClientGrpc, ClientOptions, ClientProxy, ClientProxyFactory, GrpcOptions, KafkaOptions,
    MicroserviceOptions, MqttOptions, NatsOptions, RedisOptions, RmqOptions, RpcException,
    RpcResult, Server, ServerFactory, TcpOptions,
};
use rdkafka::{
    ClientConfig,
    admin::{AdminClient, AdminOptions, NewTopic, TopicReplication},
    client::DefaultClientContext,
    error::RDKafkaErrorCode,
};
use serde_json::{Value, json};
use std::{env, net::SocketAddr, sync::Arc, time::Duration};
use tonic::{Code, Request, Response, Status, service::Routes, transport::Endpoint};

mod proto {
    tonic::include_proto!("orders.inventory.v1");
}

const PATTERN: &str = "inventory.requests";
const TIMEOUT: Duration = Duration::from_secs(12);

pub async fn prepare_kafka(brokers: &str) -> Result<(), String> {
    let admin: AdminClient<DefaultClientContext> = ClientConfig::new()
        .set("bootstrap.servers", brokers)
        .create()
        .map_err(|error| error.to_string())?;
    let reply = nest_microservices::ClientKafka::getResponsePatternName(PATTERN);
    let topics = [
        NewTopic::new(PATTERN, 1, TopicReplication::Fixed(1)),
        NewTopic::new(&reply, 1, TopicReplication::Fixed(1)),
    ];
    let options = AdminOptions::new()
        .request_timeout(Some(Duration::from_secs(8)))
        .operation_timeout(Some(Duration::from_secs(8)));
    for result in admin
        .create_topics(&topics, &options)
        .await
        .map_err(|error| error.to_string())?
    {
        match result {
            Ok(_) | Err((_, RDKafkaErrorCode::TopicAlreadyExists)) => {}
            Err((topic, error)) => return Err(format!("Kafka topic {topic}: {error}")),
        }
    }
    Ok(())
}

#[derive(Clone)]
pub enum Transport {
    Tcp(SocketAddr),
    Redis(RedisOptions),
    Nats(NatsOptions),
    Mqtt(MqttOptions),
    Rmq(RmqOptions),
    Kafka(KafkaOptions),
    Grpc(SocketAddr),
}

impl Transport {
    pub fn from_env() -> Result<Self, String> {
        let kind = env::var("ORDERS_TRANSPORT").unwrap_or_else(|_| "tcp".into());
        let setting =
            |default: &str| env::var("ORDERS_ENDPOINT").unwrap_or_else(|_| default.into());
        let address = |default: &str| {
            setting(default)
                .parse::<SocketAddr>()
                .map_err(|error| error.to_string())
        };
        Ok(match kind.as_str() {
            "tcp" => Self::Tcp(address("127.0.0.1:4300")?),
            "grpc" => Self::Grpc(address("127.0.0.1:4301")?),
            "redis" => Self::Redis(RedisOptions {
                url: setting("redis://127.0.0.1:6379/"),
                timeout: TIMEOUT,
                ..Default::default()
            }),
            "nats" => Self::Nats(NatsOptions {
                servers: vec![
                    setting("nats://127.0.0.1:4222")
                        .parse()
                        .map_err(|error| format!("NATS address: {error}"))?,
                ],
                timeout: TIMEOUT,
                ..Default::default()
            }),
            "mqtt" => {
                let address = address("127.0.0.1:1883")?;
                Self::Mqtt(MqttOptions {
                    host: address.ip().to_string(),
                    port: address.port(),
                    timeout: TIMEOUT,
                    ..Default::default()
                })
            }
            "rmq" => {
                let address = address("127.0.0.1:5672")?;
                Self::Rmq(RmqOptions {
                    host: address.ip().to_string(),
                    port: address.port(),
                    queue: env::var("ORDERS_QUEUE").unwrap_or_else(|_| "nest-orders-demo".into()),
                    timeout: TIMEOUT,
                    ..Default::default()
                })
            }
            "kafka" => Self::Kafka(KafkaOptions {
                brokers: setting("127.0.0.1:9092"),
                groupId: env::var("ORDERS_KAFKA_GROUP")
                    .unwrap_or_else(|_| "nest-orders-demo".into()),
                timeout: TIMEOUT,
                ..Default::default()
            }),
            _ => return Err(format!("Unknown inventory transport: {kind}")),
        })
    }

    pub fn client(&self) -> Result<InventoryClient, String> {
        let proxy = match self {
            Self::Tcp(address) => ClientOptions::Tcp {
                address: *address,
                options: Default::default(),
            },
            Self::Redis(options) => ClientOptions::Redis(options.clone()),
            Self::Nats(options) => ClientOptions::Nats(options.clone()),
            Self::Mqtt(options) => ClientOptions::Mqtt(options.clone()),
            Self::Rmq(options) => ClientOptions::Rmq(options.clone()),
            Self::Kafka(options) => ClientOptions::Kafka(options.clone()),
            Self::Grpc(address) => {
                let endpoint = Endpoint::from_shared(format!("http://{address}"))
                    .map_err(|error| error.to_string())?
                    .connect_timeout(TIMEOUT)
                    .timeout(TIMEOUT);
                return Ok(InventoryClient::Grpc(Arc::new(
                    ClientProxyFactory::createGrpc(endpoint),
                )));
            }
        };
        ClientProxyFactory::create(proxy)
            .map(InventoryClient::Broker)
            .map_err(|error| error.to_string())
    }

    pub fn server(&self, store: InventoryStore) -> Arc<dyn NativeTransport> {
        let registry = Arc::new(Server::default());
        let config = match self {
            Self::Tcp(address) => MicroserviceOptions::Tcp(TcpOptions {
                address: *address,
                ..Default::default()
            }),
            Self::Redis(options) => MicroserviceOptions::Redis(options.clone()),
            Self::Nats(options) => MicroserviceOptions::Nats(options.clone()),
            Self::Mqtt(options) => MicroserviceOptions::Mqtt(options.clone()),
            Self::Rmq(options) => MicroserviceOptions::Rmq(options.clone()),
            Self::Kafka(options) => MicroserviceOptions::Kafka(options.clone()),
            Self::Grpc(address) => {
                let mut routes = Routes::builder();
                routes.add_service(proto::inventory_server::InventoryServer::new(
                    GrpcInventory(store),
                ));
                return ServerFactory::create(
                    registry,
                    MicroserviceOptions::Grpc {
                        routes: routes.routes(),
                        options: GrpcOptions {
                            address: *address,
                            ..Default::default()
                        },
                    },
                );
            }
        };
        registry.addHandler(PATTERN, false, move |data, _| {
            let store = store.clone();
            async move {
                let request =
                    serde_json::from_value(data).map_err(|_| rpc_problem(Problem::InvalidOrder))?;
                let reply = store.call(request).await.map_err(rpc_problem)?;
                Ok(RpcResult::Value(json!(reply)))
            }
        });
        ServerFactory::create(registry, config)
    }
}

#[derive(Clone)]
pub enum InventoryClient {
    Broker(Arc<dyn ClientProxy>),
    Grpc(Arc<ClientGrpc>),
    Local(InventoryStore),
}

impl InventoryClient {
    pub async fn call(&self, request: InventoryRequest) -> Result<InventoryReply, Problem> {
        match self {
            Self::Broker(client) => {
                let result = client
                    .send(Value::String(PATTERN.into()), json!(request))
                    .await
                    .map_err(
                        |error| match serde_json::from_value(error.getError().clone()) {
                            Ok(problem) => problem,
                            Err(_) => {
                                eprintln!("Inventory transport: {error}");
                                Problem::Unavailable
                            }
                        },
                    )?;
                serde_json::from_value(result).map_err(|error| {
                    eprintln!("Inventory response: {error}");
                    Problem::Unavailable
                })
            }
            Self::Grpc(client) => grpc_call(client, request).await,
            Self::Local(store) => store.call(request).await,
        }
    }

    pub async fn close(&self) -> Result<(), String> {
        match self {
            Self::Broker(client) => client.close().await.map_err(|error| error.to_string()),
            Self::Grpc(client) => {
                client.close().await;
                Ok(())
            }
            Self::Local(_) => Ok(()),
        }
    }
}

fn rpc_problem(problem: Problem) -> RpcException {
    RpcException::new(json!(problem))
}

struct GrpcInventory(InventoryStore);

#[tonic::async_trait]
impl proto::inventory_server::Inventory for GrpcInventory {
    async fn reserve(
        &self,
        request: Request<proto::ReserveRequest>,
    ) -> Result<Response<proto::Reservation>, Status> {
        let request = request.into_inner();
        let reply = self
            .0
            .call(InventoryRequest::Reserve(CreateOrder {
                order_id: request.order_id,
                sku: request.sku,
                quantity: request.quantity,
            }))
            .await
            .map_err(as_status)?;
        let InventoryReply::Reserved(order) = reply else {
            return Err(Status::internal("Unexpected reservation response"));
        };
        Ok(Response::new(proto::Reservation {
            order_id: order.order_id,
            sku: order.sku,
            quantity: order.quantity,
            remaining: order.remaining,
            created: order.created,
        }))
    }

    async fn get_stock(
        &self,
        request: Request<proto::StockRequest>,
    ) -> Result<Response<proto::Stock>, Status> {
        let reply = self
            .0
            .call(InventoryRequest::Stock(request.into_inner().sku))
            .await
            .map_err(as_status)?;
        let InventoryReply::Stock(stock) = reply else {
            return Err(Status::internal("Unexpected stock response"));
        };
        Ok(Response::new(proto::Stock {
            sku: stock.sku,
            available: stock.available,
        }))
    }
}

fn as_status(problem: Problem) -> Status {
    let code = match problem {
        Problem::InvalidOrder => Code::InvalidArgument,
        Problem::UnknownProduct => Code::NotFound,
        Problem::InsufficientStock => Code::FailedPrecondition,
        Problem::OrderConflict => Code::AlreadyExists,
        Problem::Unavailable => Code::Unavailable,
        Problem::Storage => Code::Internal,
    };
    Status::new(code, problem.message())
}

fn from_status(status: Status) -> Problem {
    match status.code() {
        Code::InvalidArgument => Problem::InvalidOrder,
        Code::NotFound => Problem::UnknownProduct,
        Code::FailedPrecondition => Problem::InsufficientStock,
        Code::AlreadyExists => Problem::OrderConflict,
        Code::Internal => Problem::Storage,
        _ => Problem::Unavailable,
    }
}

async fn grpc_call(
    client: &ClientGrpc,
    request: InventoryRequest,
) -> Result<InventoryReply, Problem> {
    let mut client = client
        .getService(proto::inventory_client::InventoryClient::new)
        .await
        .map_err(|error| {
            eprintln!("Connecting to inventory gRPC: {error}");
            Problem::Unavailable
        })?;
    match request {
        InventoryRequest::Reserve(order) => {
            let order = client
                .reserve(proto::ReserveRequest {
                    order_id: order.order_id,
                    sku: order.sku,
                    quantity: order.quantity,
                })
                .await
                .map_err(from_status)?
                .into_inner();
            Ok(InventoryReply::Reserved(Reservation {
                order_id: order.order_id,
                sku: order.sku,
                quantity: order.quantity,
                remaining: order.remaining,
                created: order.created,
            }))
        }
        InventoryRequest::Stock(sku) => {
            let stock = client
                .get_stock(proto::StockRequest { sku })
                .await
                .map_err(from_status)?
                .into_inner();
            Ok(InventoryReply::Stock(Stock {
                sku: stock.sku,
                available: stock.available,
            }))
        }
    }
}
