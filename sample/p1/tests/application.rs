use std::{
    num::{NonZeroU32, NonZeroUsize},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use nest_authentication::{
    AuthenticatedUser, AuthenticationError, AuthenticationGuard, AuthenticationModule,
    PasswordHasher, TokenService, TokenServiceOptions,
};
use nest_authorization::{
    Ability, AuthorizationError, AuthorizationGuard, AuthorizationModule, AuthorizationService,
    Policy,
};
use nest_common::{HttpRequest, contracts::interceptor::NestInterceptor};
use nest_core::{
    Controller, Json, NestApplication, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeInjectable},
};
use nest_idempotency::{
    IdempotencyInterceptor, IdempotencyModule, IdempotencyStorage, IdempotentOptions,
};
use nest_observe::{ObserveModule, ObserveService, TraceHeaders};
use nest_p1_adapters::{
    BullModule, CacheModule, CqrsModule, EventEmitterModule, ScheduleModule, Scheduler,
    ServeStaticModule, TerminusModule, ThrottlerGuard, ThrottlerModule, ThrottlerPolicy,
    bull::{Job, JobOptions, Queue, RedisConnection, WorkerBuilder},
    cache_manager::CacheManager,
    cqrs::{CommandBus, EventBus, QueryBus},
    event_emitter::EventEmitter2,
    get_queue_token,
    serve_static::ServeStaticModuleOptions,
    terminus::{HealthCheckExecutor, HealthCheckStatus},
    throttler::ThrottlerStorageService,
};
use nest_resilience::{
    CancellationToken, CircuitBreakerOptions, PolicyOptions, ResilienceError, ResilienceModule,
    ResiliencePolicy, ResilienceService, RetryOptions,
};
use reqwest::Client;
use serde_json::{Value, json};
use tokio::{
    sync::Notify,
    time::{sleep, timeout},
};

#[derive(Default)]
struct DemoController {
    actions: AtomicUsize,
}

#[Controller("p1")]
impl DemoController {
    #[Post("action")]
    async fn action(&self) -> Json<Value> {
        let count = self.actions.fetch_add(1, Ordering::Relaxed) + 1;
        sleep(Duration::from_millis(280)).await;
        Json(json!({"count": count}))
    }

    #[Get("private")]
    fn private(&self) -> &'static str {
        "allowed"
    }

    #[Get("throttle")]
    fn throttle(&self) -> &'static str {
        "ok"
    }

    #[Get("trace")]
    fn trace(&self, #[Req] request: Arc<HttpRequest>) -> String {
        request.header("traceparent").unwrap_or_default().to_owned()
    }
}

#[derive(Default)]
struct App;

struct AdminPolicy;

#[async_trait::async_trait]
impl Policy for AdminPolicy {
    async fn can(
        &self,
        user: &AuthenticatedUser,
        _subject: &Value,
    ) -> Result<bool, AuthorizationError> {
        Ok(user.roles.iter().any(|role| role == "admin"))
    }
}

fn dependency<T: Send + Sync + 'static>(app: &NestApplication) -> Arc<T> {
    get(app, InjectionToken::of::<T>())
}

fn get<T: Send + Sync + 'static>(app: &NestApplication, token: InjectionToken) -> Arc<T> {
    app.get(&token, None)
        .unwrap_or_else(|error| panic!("{}: {error}", std::any::type_name::<T>()))
        .one()
        .unwrap()
        .downcast::<T>()
        .expect("matching DI provider type")
}

fn on_path(path: &'static str, interceptor: NestInterceptor) -> NestInterceptor {
    Arc::new(move |context, next| {
        if context
            .switchToHttp()
            .request()
            .is_some_and(|request| request.path == path)
        {
            interceptor(context, next)
        } else {
            next()
        }
    })
}

fn user(roles: &[&str]) -> AuthenticatedUser {
    AuthenticatedUser {
        sub: "p1-user".into(),
        roles: roles.iter().map(|role| (*role).into()).collect(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires the P1 Redis container and an OTLP receiver"]
async fn application_exercises_http_di_redis_and_telemetry() {
    let redis = std::env::var("P1_REDIS_URL").unwrap();
    let observe =
        ObserveService::otlp("nest-p1-demo", std::env::var("P1_OTLP_URL").unwrap()).unwrap();
    let (forward, mut reported) = tokio::sync::mpsc::channel(1);
    let worker_traces = observe.clone();
    let worker = BullModule::register_worker(
        "p1-jobs",
        {
            let redis = redis.clone();
            move || {
                WorkerBuilder::new("p1-jobs")
                    .connection(RedisConnection::new(&redis))
                    .poll_interval(Duration::from_millis(35))
            }
        },
        move |job: Job<Value>| {
            let (forward, worker_traces) = (forward.clone(), worker_traces.clone());
            async move {
                let headers: TraceHeaders =
                    serde_json::from_value(job.data["meta"].clone()).unwrap();
                worker_traces
                    .job("p1.order.job", &headers, async {
                        let mut propagated = TraceHeaders::new();
                        worker_traces.inject(&mut propagated);
                        let _ = forward.send((job.data["order"].clone(), propagated)).await;
                        Ok(())
                    })
                    .await
            }
        },
    );
    let mut authorization = AuthorizationService::default();
    authorization
        .register(Ability::new("read", "reports"), Arc::new(AdminPolicy))
        .unwrap();
    let mut metadata = ModuleMetadata::new::<App>("P1Demo");
    metadata.controllers.push(DemoController::provider());
    metadata.imports.extend([
        AuthenticationModule::for_root(
            TokenServiceOptions {
                secret: "test-fixture-local-key-32-bytes-minimum".into(),
                access_ttl: Duration::from_secs(30),
                refresh_ttl: Duration::from_secs(300),
            },
            NonZeroUsize::MIN,
        )
        .unwrap(),
        AuthorizationModule::register(authorization),
        IdempotencyModule::for_root(None),
        ObserveModule::for_root(observe.clone()),
        ResilienceModule::register(ResilienceService::new([(
            "demo".into(),
            PolicyOptions::default(),
        )])),
        CacheModule::register(Default::default()),
        ThrottlerModule::for_root(ThrottlerStorageService::new()),
        TerminusModule::register(),
        ScheduleModule::for_root(),
        EventEmitterModule::for_root(Default::default()),
        CqrsModule::for_root(CommandBus::new(), QueryBus::new(), EventBus::new()),
        BullModule::register_queue::<Value>("p1-jobs", &redis)
            .await
            .unwrap(),
        worker,
    ]);
    let app = nest_platform_hyper::create(
        &ModuleDefinition::static_module(metadata),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let tokens = dependency::<TokenService>(&app);
    let authorize = AuthorizationGuard::can(
        dependency::<AuthorizationService>(&app),
        Ability::new("read", "reports"),
        Arc::new(|_| Value::Null),
    );
    let idempotency = Arc::new(
        IdempotencyInterceptor::new(
            dependency::<IdempotencyStorage>(&app).0.clone(),
            IdempotentOptions::new("p1", Arc::new(|_| "customer-42".into())),
        )
        .unwrap(),
    )
    .for_http();
    app.useGlobalInterceptors(vec![
        dependency::<ObserveService>(&app).http(),
        on_path("/p1/action", idempotency),
        on_path("/p1/private", AuthenticationGuard::bearer(tokens.clone())),
        on_path("/p1/private", authorize),
        on_path(
            "/p1/throttle",
            ThrottlerGuard::enforce(
                dependency::<Mutex<ThrottlerStorageService>>(&app),
                ThrottlerPolicy {
                    limit: 1,
                    ttl: Duration::from_secs(10),
                    block_for: Duration::from_secs(10),
                },
            ),
        ),
    ]);
    ServeStaticModule::mount(
        &app,
        &ServeStaticModuleOptions {
            rootPath: Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/assets")),
            serveRoot: Some("/assets".into()),
            ..Default::default()
        },
        "",
    )
    .unwrap();
    let addr = app.listenWithHost(0, "127.0.0.1").await.unwrap();
    let base = format!("http://{addr}");
    let http = Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap();

    let action = format!("{base}/p1/action");
    assert_eq!(http.post(&action).send().await.unwrap().status(), 400);
    let send_action = |value| {
        http.post(&action)
            .header("Idempotency-Key", "order-42")
            .json(&json!({"value": value}))
            .send()
    };
    let (first, second) = tokio::join!(send_action("a"), send_action("a"));
    let first = first.unwrap();
    let second = second.unwrap();
    assert_eq!(
        u16::from(first.status().is_success()) + u16::from(second.status().is_success()),
        1
    );
    let (success, blocked) = if first.status().is_success() {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(blocked.status(), 409, "{}", blocked.text().await.unwrap());
    let status = success.status();
    assert_eq!(success.json::<Value>().await.unwrap(), json!({"count": 1}));
    let replay = send_action("a").await.unwrap();
    assert_eq!(replay.status(), status);
    assert_eq!(replay.json::<Value>().await.unwrap(), json!({"count": 1}));
    assert_eq!(send_action("b").await.unwrap().status(), 422);

    let private = format!("{base}/p1/private");
    assert_eq!(http.get(&private).send().await.unwrap().status(), 401);
    let guest = tokens.issue(user(&[])).unwrap();
    assert_eq!(
        http.get(&private)
            .bearer_auth(guest.access_token)
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    let admin = tokens.issue(user(&["admin"])).unwrap();
    assert_eq!(
        http.get(&private)
            .bearer_auth(&admin.access_token)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    let next = tokens.refresh(&admin.refresh_token).unwrap();
    assert_eq!(tokens.verify(&next.access_token).unwrap(), user(&["admin"]));
    assert!(matches!(
        tokens.refresh(&admin.refresh_token),
        Err(AuthenticationError::TokenReused)
    ));
    assert_eq!(
        http.get(&private)
            .bearer_auth(next.access_token)
            .send()
            .await
            .unwrap()
            .status(),
        401
    );

    let password = dependency::<PasswordHasher>(&app);
    let digest = password.hash("fixture-password".into()).await.unwrap();
    assert!(digest.starts_with("$argon2id$"));
    assert!(
        password
            .verify("fixture-password".into(), digest.clone())
            .await
            .unwrap()
    );
    assert!(
        !password
            .verify("incorrect-password".into(), digest)
            .await
            .unwrap()
    );

    let throttle = format!("{base}/p1/throttle");
    assert_eq!(http.get(&throttle).send().await.unwrap().status(), 200);
    assert_eq!(http.get(&throttle).send().await.unwrap().status(), 429);
    assert!(
        http.get(format!("{base}/assets/index.html"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap()
            .contains("Static assets on Core and Hyper")
    );

    let cache = dependency::<CacheManager>(&app);
    cache.set("p1", &json!({"stored": 42}), None).await.unwrap();
    assert_eq!(cache.get("p1").await.unwrap(), Some(json!({"stored": 42})));
    let health = dependency::<HealthCheckExecutor>(&app);
    let state = health
        .execute(vec![Box::new(|| {
            Box::pin(async {
                Ok([("core".into(), json!({"status": "up"}))]
                    .into_iter()
                    .collect())
            })
        })])
        .await
        .unwrap();
    assert_eq!(state.status, HealthCheckStatus::Ok);

    let emitter = dependency::<EventEmitter2>(&app);
    let events = Arc::new(AtomicUsize::new(0));
    let counter = events.clone();
    emitter.on("order.created", move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    assert_eq!(emitter.emit_single("order.created", json!(42)).unwrap(), 1);
    assert_eq!(events.load(Ordering::Relaxed), 1);
    check_cqrs(&app);

    let scheduler = dependency::<Scheduler>(&app);
    let tick = Arc::new(Notify::new());
    let notify = tick.clone();
    scheduler
        .interval("p1-tick", Duration::from_millis(25), move || {
            let notify = notify.clone();
            async move { notify.notify_one() }
        })
        .unwrap();
    timeout(Duration::from_secs(2), tick.notified())
        .await
        .unwrap();
    assert!(scheduler.stop("p1-tick").await);
    assert_eq!(
        dependency::<ResilienceService>(&app)
            .policy("demo")
            .unwrap()
            .execute(|_| async { Ok::<_, ()>(42) })
            .await
            .unwrap(),
        42
    );

    let queue = get::<Queue<Value>>(&app, get_queue_token("p1-jobs"));
    let traceparent = "00-11000000000000000000000000000042-2200000000000042-01";
    queue
        .add(
            "order",
            json!({"order": {"id": 42}, "meta": {"traceparent": traceparent}}),
            Some(JobOptions::default()),
        )
        .await
        .unwrap();
    let (job, propagated) = timeout(Duration::from_secs(8), reported.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(job, json!({"id": 42}));
    assert!(propagated["traceparent"].starts_with("00-11000000000000000000000000000042-"));

    let trace_url = format!("{base}/p1/trace");
    assert_eq!(
        http.get(&trace_url)
            .header("traceparent", traceparent)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap(),
        traceparent
    );
    let traced_client = nest_http_client::HttpClient::new(nest_http_client::HttpClientOptions {
        interceptors: vec![observe.http_client()],
        ..Default::default()
    })
    .unwrap();
    let outgoing = traced_client
        .get(&trace_url, Default::default())
        .await
        .unwrap();
    assert!(
        matches!(outgoing.data, nest_http_client::HttpResponseData::Text(text) if text.starts_with("00-"))
    );

    check_rpc(observe.clone(), traceparent).await;
    app.close().await.unwrap();
    assert_eq!(
        health.execute(Vec::new()).await.unwrap().status,
        HealthCheckStatus::ShuttingDown
    );
    assert!(
        scheduler
            .timeout("closed", Duration::from_secs(1), async {})
            .is_err()
    );
}

async fn check_rpc(observe: ObserveService, traceparent: &str) {
    use futures_util::StreamExt;
    use nest_microservices::{
        ClientProxy, ClientTCP, ClientTcpOptions, PacketMetadata, RpcException, RpcResult,
        ServerTCP, TcpOptions,
    };

    let retry = Arc::new(
        IdempotencyInterceptor::new(
            Arc::new(nest_idempotency::InMemoryIdempotencyStore::new(16)),
            IdempotentOptions::new("rpc", Arc::new(|_| "unused-http-scope".into())),
        )
        .unwrap(),
    );
    let server = ServerTCP::new(TcpOptions {
        address: ([127, 0, 0, 1], 0).into(),
        ..Default::default()
    });
    let executions = Arc::new(AtomicUsize::new(0));
    server.server().addHandler("p1.rpc", false, {
        let executions = executions.clone();
        move |payload, context| {
            let (retry, observe, executions) = (retry.clone(), observe.clone(), executions.clone());
            async move {
                let headers = context.getMetadata();
                observe
                    .rpc("p1.order.rpc", headers, async {
                        retry
                            .execute(
                                "customer-42",
                                context.getPattern(),
                                headers.get("idempotency-key").map(String::as_str),
                                &payload,
                                {
                                    let payload = payload.clone();
                                    move || {
                                        let (payload, executions) =
                                            (payload.clone(), executions.clone());
                                        async move {
                                            let count =
                                                executions.fetch_add(1, Ordering::Relaxed) + 1;
                                            Ok(json!({"input": payload, "count": count}))
                                        }
                                    }
                                },
                            )
                            .await
                            .map(RpcResult::Value)
                            .map_err(|error| RpcException::new(error.to_string()))
                    })
                    .await
            }
        }
    });
    let client = ClientTCP::new(server.listen().await.unwrap(), ClientTcpOptions::default());
    let headers = PacketMetadata::from([
        ("traceparent".into(), traceparent.to_owned()),
        ("idempotency-key".into(), "42".into()),
    ]);
    for _ in 0..2 {
        let mut result = client
            .request("p1.rpc".into(), json!("approve"), headers.clone())
            .await
            .unwrap();
        assert_eq!(
            result.next().await.unwrap().unwrap(),
            json!({"input": "approve", "count": 1})
        );
    }
    let mut conflict = client
        .request("p1.rpc".into(), json!("reject"), headers)
        .await
        .unwrap();
    assert!(conflict.next().await.unwrap().is_err());
    assert_eq!(executions.load(Ordering::Relaxed), 1);
    client.close().await.unwrap();
    server.close().await.unwrap();
}

fn check_cqrs(app: &NestApplication) {
    struct Add(u32);
    struct Read(u32);

    let commands = dependency::<Mutex<CommandBus>>(app);
    let queries = dependency::<Mutex<QueryBus>>(app);
    let mut commands = commands.lock().unwrap();
    let mut queries = queries.lock().unwrap();
    struct AddHandler;
    impl nest_p1_adapters::cqrs::CommandHandler<Add, u32> for AddHandler {
        fn execute(&self, command: &Add) -> u32 {
            command.0 + 1
        }
    }
    struct ReadHandler;
    impl nest_p1_adapters::cqrs::QueryHandler<Read, u32> for ReadHandler {
        fn execute(&self, query: &Read) -> u32 {
            query.0
        }
    }
    commands.bind::<Add, u32, _>(AddHandler);
    queries.bind::<Read, u32, _>(ReadHandler);
    let id = commands.execute::<_, u32>(Add(41)).unwrap();
    assert_eq!(queries.execute::<_, u32>(Read(id)).unwrap(), 42);
    assert!(dependency::<Mutex<EventBus>>(app).try_lock().is_ok());
}

#[tokio::test]
async fn resilience_retries_times_out_breaks_circuits_and_cancels() {
    let policy = ResiliencePolicy::new(PolicyOptions {
        retry: RetryOptions {
            attempts: NonZeroU32::new(3).unwrap(),
            ..Default::default()
        },
        ..Default::default()
    });
    assert_eq!(
        policy
            .execute(|attempt| async move {
                if attempt == 3 {
                    Ok(attempt)
                } else {
                    Err("unavailable")
                }
            })
            .await
            .unwrap(),
        3
    );
    let policy = ResiliencePolicy::new(PolicyOptions {
        timeout: Some(Duration::from_millis(10)),
        circuit_breaker: Some(CircuitBreakerOptions {
            failure_threshold: NonZeroU32::MIN,
            open_for: Duration::from_millis(90),
        }),
        ..Default::default()
    });
    let timed_out = policy
        .execute(|_| async {
            sleep(Duration::from_secs(1)).await;
            Ok::<_, ()>(())
        })
        .await;
    assert_eq!(timed_out, Err(ResilienceError::Timeout));
    assert_eq!(
        policy.execute(|_| async { Ok::<_, ()>(42) }).await,
        Err(ResilienceError::CircuitOpen)
    );
    assert_eq!(
        policy
            .execute_or_else(|_| async { Ok::<_, ()>(1) }, |_| async { Ok(42) })
            .await
            .unwrap(),
        42
    );
    sleep(Duration::from_millis(110)).await;
    assert_eq!(
        policy.execute(|_| async { Ok::<_, ()>(1) }).await.unwrap(),
        1
    );

    let policy = ResiliencePolicy::new(PolicyOptions {
        bulkhead: Some(NonZeroUsize::MIN),
        ..Default::default()
    });
    let signal = CancellationToken::new();
    let started = Notify::new();
    let running = policy.execute_with_signal(
        &signal,
        |_| async {
            started.notify_one();
            std::future::pending::<Result<(), ()>>().await
        },
        |_| true,
    );
    let contender = async {
        started.notified().await;
        let result = policy.execute(|_| async { Ok::<_, ()>(1) }).await;
        signal.cancel();
        result
    };
    let (running, contender) = tokio::join!(running, contender);
    assert_eq!(running, Err(ResilienceError::Cancelled));
    assert_eq!(contender, Err(ResilienceError::BulkheadFull));
    assert_eq!(
        policy.execute(|_| async { Ok::<_, ()>(42) }).await.unwrap(),
        42
    );
}
