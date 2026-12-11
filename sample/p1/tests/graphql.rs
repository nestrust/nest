use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

use async_graphql::{
    Context, EmptySubscription, Error, ErrorExtensions, Guard, InputObject, Object, Request,
    Response, Schema, SimpleObject,
};
use nest_common::HttpRequest;
use nest_core::{
    Controller, Json, NestFactoryOptions,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeInjectable},
};
use nest_idempotency::{
    IdempotencyInterceptor, IdempotencyModule, IdempotencyStorage, IdempotentOptions,
    graphql::{GraphqlIdempotency, Idempotent, execute_http},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Notify;

struct Query;

#[Object]
impl Query {
    async fn ready(&self) -> bool {
        true
    }
}

#[derive(Default)]
struct Mutation {
    calls: AtomicU32,
    ordinary: AtomicU32,
}

#[derive(Default)]
struct RaceBarrier {
    entered: Notify,
    release: Notify,
}

#[derive(Serialize, Deserialize, SimpleObject)]
struct Receipt {
    call: u32,
    amount: i32,
}

#[derive(InputObject)]
struct Refund {
    request_key: String,
    amount: i32,
}

struct UserGuard;

impl Guard for UserGuard {
    async fn check(&self, ctx: &Context<'_>) -> async_graphql::Result<()> {
        let http = ctx.data::<Arc<HttpRequest>>()?;
        if http.header("x-account").is_none() || http.header("x-deny") == Some("yes") {
            return Err(Error::new("Forbidden").extend_with(|_, ext| ext.set("code", "FORBIDDEN")));
        }
        Ok(())
    }
}

#[Idempotent]
#[Object]
impl Mutation {
    #[Idempotent]
    #[graphql(guard = "UserGuard")]
    async fn checkout(
        &self,
        context: &Context<'_>,
        amount: i32,
        idempotency_key: Option<String>,
    ) -> async_graphql::Result<Receipt> {
        let _ = idempotency_key;
        let call = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if amount == 42 {
            let barrier = context.data::<Arc<RaceBarrier>>()?;
            barrier.entered.notify_one();
            barrier.release.notified().await;
        }
        if amount < 0 {
            return Err(Error::new(format!("declined at call {call}"))
                .extend_with(|_, ext| ext.set("code", "BAD_USER_INPUT")));
        }
        Ok(Receipt { call, amount })
    }

    #[Idempotent(arg = "input.requestKey")]
    async fn refund(&self, input: Refund) -> async_graphql::Result<i32> {
        Ok(input.amount)
    }

    #[Idempotent(header = "x-request-token")]
    async fn by_header(&self, amount: i32) -> async_graphql::Result<i32> {
        Ok(amount)
    }

    async fn ordinary(&self) -> u32 {
        self.ordinary.fetch_add(1, Ordering::SeqCst) + 1
    }
}

struct GraphqlController(Schema<Query, Mutation, EmptySubscription>);
#[derive(Default)]
struct App;

#[Controller("graphql")]
impl GraphqlController {
    #[Inject]
    fn new(storage: Arc<IdempotencyStorage>) -> Self {
        let options = IdempotentOptions::new(
            "graphql-fixture",
            Arc::new(|request| request.header("x-account").unwrap_or_default().to_owned()),
        );
        let interceptor =
            Arc::new(IdempotencyInterceptor::new(storage.0.clone(), options).unwrap());
        let mut graphql = GraphqlIdempotency::new(interceptor);
        graphql.required = true;
        Self(
            Schema::build(Query, Mutation::default(), EmptySubscription)
                .data(graphql)
                .data(Arc::new(RaceBarrier::default()))
                .finish(),
        )
    }

    #[Post("/")]
    #[HttpCode(200)]
    async fn execute(
        &self,
        #[Body] request: Json<Request>,
        #[Req] http: Arc<HttpRequest>,
    ) -> Json<Response> {
        Json(execute_http(&self.0, request.0, http).await)
    }

    #[Post("release")]
    fn release(&self) -> &'static str {
        self.0
            .data::<Arc<RaceBarrier>>()
            .unwrap()
            .release
            .notify_one();
        "released"
    }

    #[Get("started")]
    async fn started(&self) -> &'static str {
        self.0
            .data::<Arc<RaceBarrier>>()
            .unwrap()
            .entered
            .notified()
            .await;
        "started"
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn graphql_replays_marked_resolvers_and_preserves_guards() {
    let mut root = ModuleMetadata::new::<App>("GraphqlParity");
    root.imports.push(IdempotencyModule::for_root(None));
    root.controllers.push(GraphqlController::provider());
    let app = nest_platform_hyper::create(
        &ModuleDefinition::static_module(root),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let base = format!(
        "http://{}",
        app.listenWithHost(0, "127.0.0.1").await.unwrap()
    );
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .unwrap();
    let graph = |query: &str| {
        http.post(format!("{base}/graphql"))
            .header("x-account", "user-a")
            .json(&json!({"query": query}))
    };
    let call = |query: &str, key: &str| graph(query).header("idempotency-key", key);

    let missing = send(graph("mutation { checkout(amount: 4) { call } }")).await;
    assert_eq!(
        missing["errors"][0]["extensions"]["code"],
        "IDEMPOTENCY_KEY_REQUIRED"
    );
    let invalid = send(
        graph("mutation { checkout(amount: 4) { call } }")
            .header("idempotency-key", "same")
            .header("idempotency-key", "other"),
    )
    .await;
    assert_eq!(
        invalid["errors"][0]["extensions"]["code"],
        "IDEMPOTENCY_KEY_INVALID"
    );

    let a = send(call("mutation { checkout(amount: 4) { call } }", "key-a")).await;
    let b = send(call(
        "mutation { checkout(amount: 4) { amount call } }",
        "key-a",
    ))
    .await;
    assert_eq!(a["data"]["checkout"]["call"], 1);
    assert_eq!(b["data"]["checkout"], json!({"amount": 4, "call": 1}));
    let denied =
        send(call("mutation { checkout(amount: 4) { call } }", "key-a").header("x-deny", "yes"))
            .await;
    assert_eq!(denied["errors"][0]["extensions"]["code"], "FORBIDDEN");
    let other_user = send(
        http.post(format!("{base}/graphql"))
            .header("x-account", "user-b")
            .header("idempotency-key", "key-a")
            .json(&json!({"query": "mutation { checkout(amount: 4) { call } }"})),
    )
    .await;
    assert_eq!(other_user["data"]["checkout"]["call"], 2);

    let both =
        "mutation { first: checkout(amount: 4) { call } second: checkout(amount: 9) { call } }";
    let result = send(call(both, "two-aliases")).await;
    assert_eq!(
        result["data"],
        json!({"first":{"call":3},"second":{"call":4}})
    );
    assert_eq!(
        send(call(both, "two-aliases")).await["data"],
        result["data"]
    );
    let mismatch = send(call(
        "mutation { first: checkout(amount: 93) { call } }",
        "two-aliases",
    ))
    .await;
    assert_eq!(mismatch["errors"][0]["extensions"]["httpStatus"], 422);
    assert_eq!(
        mismatch["errors"][0]["extensions"]["code"],
        "IDEMPOTENCY_KEY_REUSED"
    );
    assert_eq!(mismatch["errors"][0]["path"], json!(["first"]));

    let declined = "mutation { checkout(amount: -1) { call } }";
    let first_error = send(call(declined, "declined")).await;
    let replay_error = send(call(declined, "declined")).await;
    assert_eq!(
        first_error["errors"][0]["extensions"]["code"],
        "BAD_USER_INPUT"
    );
    assert_eq!(
        first_error["errors"][0]["message"],
        replay_error["errors"][0]["message"]
    );

    let with_argument = r#"mutation { checkout(amount: 7, idempotencyKey: "arg") { call } }"#;
    let from_arg = send(call(with_argument, "header-1")).await;
    assert_eq!(from_arg["data"]["checkout"]["call"], 6);
    assert_eq!(
        send(call(with_argument, "header-2")).await["data"],
        from_arg["data"]
    );
    assert_eq!(
        send(graph(
            r#"mutation { refund(input: {requestKey: "nested", amount: 7}) }"#
        ))
        .await["data"]["refund"],
        7
    );
    assert_eq!(
        send(graph("mutation { byHeader(amount: 5) }").header("x-request-token", "custom")).await["data"]
            ["byHeader"],
        5
    );

    assert_eq!(
        send(graph("mutation { ordinary }")).await["data"]["ordinary"],
        1
    );
    assert_eq!(
        send(graph("mutation { ordinary }")).await["data"]["ordinary"],
        2
    );
    assert_eq!(send(graph("{ ready }")).await["data"]["ready"], true);

    let mutation = "mutation { checkout(amount: 42) { call } }";
    let pending = tokio::spawn(send(call(mutation, "race")));
    http.get(format!("{base}/graphql/started"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let collision = send(call(mutation, "race")).await;
    assert_eq!(
        collision["errors"][0]["extensions"],
        json!({"code":"IDEMPOTENCY_KEY_IN_USE","httpStatus":409,"retryAfter":1})
    );
    let unrelated = send(call(
        "mutation { checkout(amount: 8) { amount } }",
        "separate",
    ))
    .await;
    assert_eq!(unrelated["data"]["checkout"]["amount"], 8);
    http.post(format!("{base}/graphql/release"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let finished = pending.await.unwrap();
    assert_eq!(finished["data"]["checkout"]["call"], 7);
    assert_eq!(send(call(mutation, "race")).await["data"], finished["data"]);

    app.close().await.unwrap();
}

async fn send(request: reqwest::RequestBuilder) -> Value {
    let response = request.send().await.unwrap();
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

#[derive(Default)]
struct MarkedMutations(AtomicU32);

#[Idempotent(all)]
#[Object]
impl MarkedMutations {
    async fn increment(&self, idempotency_key: Option<String>) -> async_graphql::Result<u32> {
        let _ = idempotency_key;
        Ok(self.0.fetch_add(1, Ordering::SeqCst) + 1)
    }
}

#[tokio::test]
async fn graphql_class_marker_defaults_to_optional_keys() {
    let store = Arc::new(nest_idempotency::InMemoryIdempotencyStore::default());
    let options = IdempotentOptions::new("class-marker", Arc::new(|_| String::new()));
    let interceptor = Arc::new(IdempotencyInterceptor::new(store, options).unwrap());
    let schema = Schema::build(Query, MarkedMutations::default(), EmptySubscription)
        .data(GraphqlIdempotency::new(interceptor))
        .finish();

    for count in [1, 2] {
        let result = schema.execute("mutation { increment }").await;
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.data.into_json().unwrap(),
            json!({"increment": count})
        );
    }
    for _ in 0..2 {
        let result = schema
            .execute(r#"mutation { increment(idempotencyKey: "key") }"#)
            .await;
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.data.into_json().unwrap(), json!({"increment": 3}));
    }
}
