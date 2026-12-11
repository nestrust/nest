use nest_config::{ConfigModule, ConfigModuleOptions, ConfigService, EnvFilePath};
use nest_core::{
    NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata},
};
use nest_http_client::{
    HttpBody, HttpClient, HttpClientModule, HttpClientOptions, HttpClientRegisterOptions,
    HttpRequestOptions, HttpResponseType, HttpRetryOptions, HttpSharedOptions, RedirectMode,
    get_http_client_token,
    header::{HeaderName, HeaderValue},
};
use nest_jwt::{JwtModuleOptions, JwtVerifyOptions};
use nest_orders_demo::{
    api::{self, OrderEvents},
    domain::{CreateOrder, Reservation, Stock},
    storage::{
        InventoryStore, migrations::SCHEMAS, mysql::MySqlInventoryStore,
        postgres::PostgresInventoryStore,
    },
    transport::{Transport, prepare_kafka},
};
use nest_outbox::{OutboxRelay, OutboxStore};
use nest_platform_hyper::rustls::{
    self,
    pki_types::{CertificateDer, PrivatePkcs8KeyDer},
};
use nest_platform_socket_io::{IoAdapter, IoAdapterOptions};
use nest_platform_ws::{WsAdapter, WsAdapterOptions};
use nest_sea::{SeaModule, sea_orm::DatabaseConnection};
use nest_store_kit::{
    MySqlExecutor, PgExecutor,
    cli::{SqlDialect, run_store_cli},
};
use nest_swagger::{DocumentBuilder, SwaggerModule};
use serde_json::json;
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
    time::Duration,
};
use tokio::io::{AsyncBufReadExt, BufReader};

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> Result<ExitCode, String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("api") => {
            let (module, config) = load_config()?;
            run_api(Transport::from_env()?, module, config).await
        }
        Some("inventory") => run_inventory(Transport::from_env()?).await,
        Some("outbox") => run_outbox().await,
        Some("migrations") => return run_migrations(args).await,
        Some("prepare-kafka") => {
            let brokers = args
                .next()
                .ok_or("Usage: nest-orders-demo prepare-kafka <broker-address>")?;
            prepare_kafka(&brokers).await
        }
        Some("cert") => {
            let path = args
                .next()
                .ok_or("Usage: nest-orders-demo cert <directory>")?;
            generate_certificate(Path::new(&path))
        }
        _ => Err(
            "Usage: nest-orders-demo <api|inventory|outbox|migrations|prepare-kafka|cert>".into(),
        ),
    }?;
    Ok(ExitCode::SUCCESS)
}

#[derive(Default)]
struct InventoryModule;

async fn run_inventory(transport: Transport) -> Result<(), String> {
    let (config_module, config) = load_config()?;
    let mut module = ModuleMetadata::new::<InventoryModule>("InventoryModule");
    module.imports.push(config_module);
    let database_url = config_text(&config, "ORDERS_DATABASE_URL")?;
    let store = if let Some(url) = &database_url {
        match SqlDialect::from_url(url).map_err(|error| error.to_string())? {
            SqlDialect::Postgres => {
                let db = connect_postgres(url).await?;
                module.imports.push(SeaModule::for_postgres(&db));
                InventoryStore::Postgres(PostgresInventoryStore::open(db).await?)
            }
            SqlDialect::MySql => {
                let db = connect_mysql(url).await?;
                module.imports.push(SeaModule::for_mysql(&db));
                InventoryStore::MySql(MySqlInventoryStore::open(db).await?)
            }
        }
    } else {
        let path = config_text(&config, "ORDERS_DB")?
            .map(PathBuf::from)
            .unwrap_or_else(|| "orders.sqlite".into());
        InventoryStore::open(path).await?
    };
    let definition = ModuleDefinition::dynamic_module(module);
    let service = NestFactory::createMicroservice(
        &definition,
        NestFactoryOptions::default(),
        transport.server(store),
    )
    .await?;
    if database_url.is_some() {
        let connection = service
            .getApplicationContext()
            .get(&InjectionToken::of::<DatabaseConnection>(), None)?
            .one()?
            .downcast::<DatabaseConnection>()
            .map_err(|_| "SeaModule did not provide a DatabaseConnection")?;
        connection.ping().await.map_err(|error| error.to_string())?;
    }
    service.listen().await?;
    println!("INVENTORY_READY");
    wait_for_shutdown().await?;
    service.close().await?;
    println!("INVENTORY_STOPPED");
    Ok(())
}

async fn run_api(
    transport: Transport,
    config_module: ModuleDefinition,
    config: Arc<ConfigService>,
) -> Result<(), String> {
    let client = transport.client()?;
    let events = Arc::new(OrderEvents::default());
    let jwt = config_text(&config, "ORDERS_JWT_SECRET")?
        .map(jwt_options)
        .transpose()?;
    let protected = jwt.is_some();
    let definition = api::configured_definition(client.clone(), events.clone(), config_module, jwt);
    let options = NestFactoryOptions::default();
    let app = match env::var_os("ORDERS_TLS_DIRECTORY") {
        Some(path) => {
            let tls = Arc::new(load_tls(Path::new(&path))?);
            nest_platform_hyper::createHttps(&definition, options, tls).await?
        }
        None => nest_platform_hyper::create(&definition, options).await?,
    };
    app.setGlobalPrefix("api");
    let config = app
        .get(&InjectionToken::of::<ConfigService>(), None)?
        .one()?
        .downcast::<ConfigService>()
        .map_err(|_| "ConfigModule did not provide a ConfigService")?;
    let mode = config_text(&config, "ORDERS_WEBSOCKET")?.unwrap_or_else(|| "raw".into());
    match mode.as_str() {
        "raw" => app.useWebSocketAdapter(Arc::new(WsAdapter::new(
            events.gateway(client.clone())?,
            WsAdapterOptions::default(),
        )))?,
        "socketio" => app.useWebSocketAdapter(Arc::new(IoAdapter::new(
            events.gateway(client.clone())?,
            IoAdapterOptions::default(),
        )))?,
        "off" => {}
        _ => return Err(format!("Unknown WebSocket mode: {mode}")),
    }
    let port = config_text(&config, "ORDERS_HTTP_PORT")?
        .unwrap_or_else(|| "8080".into())
        .parse::<u16>()
        .map_err(|error| error.to_string())?;
    let mut document = DocumentBuilder::new();
    document
        .setTitle("Nest Orders Demo")
        .setVersion("1.0.0")
        .addSchema::<CreateOrder>()
        .addSchema::<Reservation>()
        .addSchema::<Stock>();
    let mut metadata = BTreeMap::from([
        (
            ("POST".into(), "/api/inventory/orders".into()),
            json!({
                "requestBody": {
                    "required": true,
                    "content": {"application/json": {"schema": {"$ref": "#/components/schemas/CreateOrder"}}}
                },
                "responses": {
                    "201": {
                        "description": "Order reservation",
                        "content": {"application/json": {"schema": {"$ref": "#/components/schemas/Reservation"}}}
                    },
                    "400": {"description": "Invalid order"},
                    "409": {"description": "Insufficient stock or conflicting order ID"}
                }
            }),
        ),
        (
            ("GET".into(), "/api/inventory/stock/:sku".into()),
            json!({
                "responses": {
                    "200": {
                        "description": "Product stock",
                        "content": {"application/json": {"schema": {"$ref": "#/components/schemas/Stock"}}}
                    },
                    "404": {"description": "Unknown product"}
                }
            }),
        ),
    ]);
    if protected {
        document.addBearerAuth(None, None);
        metadata.insert(
            ("GET".into(), "/api/auth/profile".into()),
            json!({
                "security": [{"bearer": []}],
                "responses": {"200": {"description": "User profile"}, "401": {"description": "Unauthorized"}}
            }),
        );
    }
    let document = SwaggerModule::create_document(&app, document.build(), &metadata).await?;
    SwaggerModule::setup("/api/openapi.json", &app, document)?;
    app.listenWithHost(port, "127.0.0.1").await?;
    println!("API_READY {}", app.getUrl().await?);
    wait_for_shutdown().await?;
    let app_result = app.close().await;
    let client_result = client.close().await;
    app_result.and(client_result)?;
    println!("API_STOPPED");
    Ok(())
}

fn load_config() -> Result<(ModuleDefinition, Arc<ConfigService>), String> {
    ConfigModule::for_root(ConfigModuleOptions {
        env_file_path: env::var_os("ORDERS_ENV_FILE").map(|path| EnvFilePath::Single(path.into())),
        ..Default::default()
    })
    .map_err(|error| error.to_string())
}

fn config_text(config: &ConfigService, key: &str) -> Result<Option<String>, String> {
    config
        .get_typed(key)
        .map_err(|error| format!("{key}: {error}"))
}

fn jwt_options(secret: String) -> Result<JwtModuleOptions, String> {
    if secret.len() < 32 {
        return Err("ORDERS_JWT_SECRET must contain at least 32 bytes".into());
    }
    let mut verify = JwtVerifyOptions::default();
    verify.validation.set_required_spec_claims(&["sub", "exp"]);
    verify.validation.leeway = 0;
    Ok(JwtModuleOptions {
        secret: Some(secret.into()),
        verifyOptions: Some(verify),
        ..Default::default()
    })
}

async fn connect_postgres(url: &str) -> Result<PgExecutor, String> {
    PgExecutor::connect(url, 8)
        .await
        .map_err(|error| error.to_string())
}

async fn connect_mysql(url: &str) -> Result<MySqlExecutor, String> {
    MySqlExecutor::connect(url, 8)
        .await
        .map_err(|error| error.to_string())
}

async fn run_migrations(args: impl IntoIterator<Item = String>) -> Result<ExitCode, String> {
    let (_, config) = load_config()?;
    let url =
        config_text(&config, "DATABASE_URL")?.or(config_text(&config, "ORDERS_DATABASE_URL")?);
    let output = run_store_cli("nest-orders-demo migrations", SCHEMAS, args, url.as_deref())
        .await
        .map_err(|error| error.to_string())?;
    print!("{}", output.text);
    Ok(ExitCode::from(output.code))
}

async fn run_outbox() -> Result<(), String> {
    let (_, config) = load_config()?;
    let db =
        config_text(&config, "ORDERS_DATABASE_URL")?.ok_or("ORDERS_DATABASE_URL is required")?;
    let receiver = config_text(&config, "ORDERS_OUTBOX_RECEIVER")?
        .ok_or("ORDERS_OUTBOX_RECEIVER is required")?;
    let store = match SqlDialect::from_url(&db).map_err(|error| error.to_string())? {
        SqlDialect::Postgres => OutboxStore::Postgres(
            PostgresInventoryStore::open(connect_postgres(&db).await?)
                .await?
                .outbox(),
        ),
        SqlDialect::MySql => OutboxStore::MySql(
            MySqlInventoryStore::open(connect_mysql(&db).await?)
                .await?
                .outbox(),
        ),
    };
    let relay = OutboxRelay::new(store, Duration::from_secs(3));
    let http_module = HttpClientModule::register(HttpClientRegisterOptions {
        name: Some("outbox".into()),
        client: HttpClientOptions {
            shared: HttpSharedOptions {
                redirect: Some(RedirectMode::Manual),
                timeout: Some(Duration::from_secs(3)),
                retry: Some(HttpRetryOptions::single_attempt()),
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    });
    let http =
        NestFactory::createApplicationContext(&http_module, NestFactoryOptions::default()).await?;
    let client = http
        .get(&get_http_client_token(Some("outbox")), None)?
        .one()?
        .downcast::<HttpClient>()
        .map_err(|_| "Outbox HTTP client is missing from DI")?;
    let shutdown = wait_for_shutdown();
    tokio::pin!(shutdown);
    println!("OUTBOX_READY");
    let running = loop {
        let delivery = relay.run_once(|event| {
            let client = &client;
            let receiver = &receiver;
            async move {
                let mut request = HttpRequestOptions {
                    body: Some(HttpBody::Json(json!(event))),
                    response_type: HttpResponseType::Response,
                    ..Default::default()
                };
                let key = HeaderValue::from_str(&event.id.to_string())
                    .map_err(|error| error.to_string())?;
                request
                    .shared
                    .headers
                    .set(HeaderName::from_static("idempotency-key"), key);
                client
                    .post(receiver, request)
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            }
        });
        let result = tokio::select! {
            biased;
            result = &mut shutdown => break result,
            result = delivery => result,
        };
        match result {
            Ok(true) => continue,
            Ok(false) => {}
            Err(error) => eprintln!("{error}"),
        }
        tokio::select! {
            result = &mut shutdown => break result,
            () = tokio::time::sleep(Duration::from_millis(250)) => {}
        }
    };
    let closed = http.close(None).await;
    running.and(closed)?;
    println!("OUTBOX_STOPPED");
    Ok(())
}

async fn wait_for_shutdown() -> Result<(), String> {
    if env::var_os("ORDERS_STOP_ON_STDIN").is_some() {
        let mut line = String::new();
        BufReader::new(tokio::io::stdin())
            .read_line(&mut line)
            .await
            .map(|_| ())
            .map_err(|error| error.to_string())
    } else {
        tokio::signal::ctrl_c()
            .await
            .map_err(|error| error.to_string())
    }
}

fn generate_certificate(directory: &Path) -> Result<(), String> {
    let identity = rcgen::generate_simple_self_signed(vec!["localhost".into(), "127.0.0.1".into()])
        .map_err(|error| error.to_string())?;
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    std::fs::write(directory.join("server.der"), identity.cert.der())
        .map_err(|error| error.to_string())?;
    std::fs::write(directory.join("server.pem"), identity.cert.pem())
        .map_err(|error| error.to_string())?;
    std::fs::write(
        directory.join("key.der"),
        identity.signing_key.serialize_der(),
    )
    .map_err(|error| error.to_string())
}

fn load_tls(directory: &Path) -> Result<rustls::ServerConfig, String> {
    let certificate =
        std::fs::read(directory.join("server.der")).map_err(|error| error.to_string())?;
    let private_key =
        std::fs::read(directory.join("key.der")).map_err(|error| error.to_string())?;
    rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(certificate)],
            PrivatePkcs8KeyDer::from(private_key).into(),
        )
        .map_err(|error| error.to_string())
}
