use serde::{Deserialize, Serialize};

pub trait ClientProxy {
    fn send(&self, pattern: &str, payload: &str) -> String;
}

#[derive(Debug, Clone)]
pub struct StaticClientProxy {
    response: String,
}

impl StaticClientProxy {
    pub fn new(response: impl Into<String>) -> Self {
        Self {
            response: response.into(),
        }
    }
}

impl ClientProxy for StaticClientProxy {
    fn send(&self, _pattern: &str, _payload: &str) -> String {
        self.response.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloResponses {
    pub tcp: String,
    pub redis: String,
    pub rabbit_mq: String,
    pub nats: String,
    pub private_http: String,
}

#[derive(Debug, Clone)]
pub struct AppService<Tcp, Redis, RabbitMq, Nats>
where
    Tcp: ClientProxy,
    Redis: ClientProxy,
    RabbitMq: ClientProxy,
    Nats: ClientProxy,
{
    tcp_service: Tcp,
    redis_service: Redis,
    rmq_service: RabbitMq,
    nats_service: Nats,
    private_http_response: String,
}

impl<Tcp, Redis, RabbitMq, Nats> AppService<Tcp, Redis, RabbitMq, Nats>
where
    Tcp: ClientProxy,
    Redis: ClientProxy,
    RabbitMq: ClientProxy,
    Nats: ClientProxy,
{
    pub fn new(
        tcp_service: Tcp,
        redis_service: Redis,
        rmq_service: RabbitMq,
        nats_service: Nats,
        private_http_response: impl Into<String>,
    ) -> Self {
        Self {
            tcp_service,
            redis_service,
            rmq_service,
            nats_service,
            private_http_response: private_http_response.into(),
        }
    }

    pub fn say_hello(&self) -> HelloResponses {
        HelloResponses {
            tcp: self.say_hello_to_tcp_service(),
            redis: self.say_hello_to_redis_service(),
            rabbit_mq: self.say_hello_to_rmq_service(),
            nats: self.say_hello_to_nats_service(),
            private_http: self.say_hello_to_private_http_service(),
        }
    }

    pub fn say_hello_to_tcp_service(&self) -> String {
        self.tcp_service.send("getHello", "")
    }

    pub fn say_hello_to_redis_service(&self) -> String {
        self.redis_service.send("getHello", "")
    }

    pub fn say_hello_to_rabbitmq_service(&self) -> String {
        self.rmq_service.send("getHello", "")
    }

    pub fn say_hello_to_rmq_service(&self) -> String {
        self.say_hello_to_rabbitmq_service()
    }

    pub fn say_hello_to_nats_service(&self) -> String {
        self.nats_service.send("getHello", "")
    }

    pub fn say_hello_to_private_http_service(&self) -> String {
        self.private_http_response.clone()
    }
}

impl Default
    for AppService<StaticClientProxy, StaticClientProxy, StaticClientProxy, StaticClientProxy>
{
    fn default() -> Self {
        Self::new(
            StaticClientProxy::new("Hello from \"TCP\" service!"),
            StaticClientProxy::new("Hello from \"Redis\" service!"),
            StaticClientProxy::new("Hello from \"RabbitMQ\" service!"),
            StaticClientProxy::new("Hello from \"NATS\" service!"),
            "Hello from \"private-http\" service!",
        )
    }
}
