use mau_recipes::{
    recipe_01_http,
    recipe_02_microservices::apps::{
        http_gateway, nats_service, private_http, redis_service, rmq_service, tcp_service,
    },
    recipe_03_kafka, recipe_04_grpc, recipe_05_databases, recipe_06_cron_job, recipe_07_lambda,
};

#[test]
fn http_recipe_returns_hello_world() {
    let app = recipe_01_http::src::main::bootstrap();
    assert_eq!(app.app_controller.get_hello(), "Hello World!");
}

#[test]
fn microservice_recipes_return_upstream_messages() {
    assert_eq!(
        tcp_service::src::main::bootstrap()
            .tcp_service_controller
            .get_hello(),
        "Hello from \"TCP\" service!"
    );
    assert_eq!(
        redis_service::src::main::bootstrap()
            .redis_service_controller
            .get_hello(),
        "Hello from \"Redis\" service!"
    );
    assert_eq!(
        rmq_service::src::main::bootstrap()
            .rmq_service_controller
            .get_hello(),
        "Hello from \"RabbitMQ\" service!"
    );
    assert_eq!(
        nats_service::src::main::bootstrap()
            .nats_service_controller
            .get_hello(),
        "Hello from \"NATS\" service!"
    );
    assert_eq!(
        private_http::src::main::bootstrap()
            .private_http_controller
            .get_hello(),
        "Hello from \"private-http\" service!"
    );

    let responses = http_gateway::src::main::bootstrap()
        .app_controller
        .say_hello();
    assert_eq!(responses.tcp, "Hello from \"TCP\" service!");
    assert_eq!(responses.redis, "Hello from \"Redis\" service!");
    assert_eq!(responses.rabbit_mq, "Hello from \"RabbitMQ\" service!");
    assert_eq!(responses.nats, "Hello from \"NATS\" service!");
    assert_eq!(
        responses.private_http,
        "Hello from \"private-http\" service!"
    );
}

#[test]
fn kafka_recipe_preserves_ping_contract() {
    let producer = recipe_03_kafka::apps::producer::src::main::bootstrap();
    assert_eq!(producer.app_controller.ping(), "Message sent");
    let consumer = recipe_03_kafka::apps::consumer::src::main::bootstrap();
    assert_eq!(consumer.consumer_controller.handle_ping("ping"), "ping");
}

#[test]
fn grpc_recipe_finds_heroes_by_id() {
    let server = recipe_04_grpc::apps::server::src::main::bootstrap();
    assert_eq!(
        server
            .heroes_controller
            .find_one(recipe_04_grpc::libs::hero::src::HeroById { id: 1 })
            .unwrap()
            .name,
        "John"
    );
    let client = recipe_04_grpc::apps::client::src::main::bootstrap();
    assert_eq!(client.app_controller.find_one_hero(2).unwrap().name, "Doe");
}

#[test]
fn database_recipe_has_app_and_redis_shutdown() {
    let app = recipe_05_databases::src::main::bootstrap();
    assert_eq!(app.app_controller.get_hello(), "Hello World!");

    let mut redis = recipe_05_databases::src::redis::IoRedisClient::default();
    assert_eq!(
        redis.on_application_shutdown(),
        recipe_05_databases::src::redis::RedisClientState::Closed
    );
}

#[test]
fn cron_and_lambda_recipes_keep_entrypoint_behavior() {
    assert_eq!(
        recipe_06_cron_job::src::main::bootstrap()
            .app_service
            .run("2026-05-30T00:00:00.000Z"),
        "{\"message\":\"My cron job just ran!\",\"date\":\"2026-05-30T00:00:00.000Z\"}"
    );

    let response = recipe_07_lambda::src::handler(recipe_07_lambda::src::LambdaEvent {
        path: "/".to_string(),
        http_method: "GET".to_string(),
    });
    assert_eq!(response.status_code, 200);
    assert_eq!(response.body, "\"Hello World!\"");
}
