use nest_common::HttpRequest;
use nest_core::{
    Controller, HttpError, Json, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        ModuleDefinition, ModuleMetadata, NativeInjectable, NativeProvider,
    },
};
use nest_i18n::{FluentArgs, I18nLocale, I18nModule, I18nService};
use nest_mail::{AsyncSmtpTransport, MailModule, MailService, SendMail};
use nest_outbox::{
    Delivery, OutboxInboxService, OutboxRelay, OutboxRetry, OutboxStore, PostgresOutboxStore,
};
use nest_storage::{Disk, Storage, StorageModule, object_store};
use nest_store_kit::{PgExecutor, StoreSchema};
use nest_webhooks::{WebhookEndpoint, WebhookSigner, WebhooksService};
use serde_json::{Value, json};
use std::{
    num::NonZeroU32,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

#[derive(Default)]
struct App;

struct LocaleController(Arc<I18nService>);

#[Controller("locale")]
impl LocaleController {
    #[Inject]
    fn new(i18n: Arc<I18nService>) -> Self {
        Self(i18n)
    }

    #[Get("/")]
    fn greeting(&self, #[Req] request: Arc<HttpRequest>) -> Result<Json<Value>, HttpError> {
        let locale = request
            .extensions
            .get::<I18nLocale>()
            .ok_or_else(|| HttpError::new(500, "missing locale"))?;
        let mut args = FluentArgs::new();
        args.set("name", "Ada");
        let value = self
            .0
            .translate(&locale.0, "hello", Some(&args))
            .map_err(|error| HttpError::new(500, error.to_string()))?;
        Ok(Json(json!({"message":value,"locale":locale.0.to_string()})))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires Mailpit and MinIO from the P2 Docker runner"]
async fn storage_i18n_and_mail_on_real_app() {
    let assets = tempfile::tempdir().unwrap();
    let endpoint = std::env::var("P2_S3_URL").unwrap();
    let minio = object_store::aws::AmazonS3Builder::new()
        .with_endpoint(&endpoint)
        .with_allow_http(true)
        .with_region("us-east-1")
        .with_bucket_name("p2-demo")
        .with_access_key_id("p2minio")
        .with_secret_access_key("p2-minio-password");
    let bucket = minio.clone().build().unwrap();
    use object_store::signer::Signer;
    let create = bucket
        .signed_url(
            "PUT".parse().unwrap(),
            &object_store::path::Path::default(),
            Duration::from_secs(40),
        )
        .await
        .unwrap();
    let client = reqwest::Client::new();
    let status = client.put(create).send().await.unwrap().status();
    assert!(
        status.is_success() || status.as_u16() == 409,
        "MinIO create bucket {status}"
    );

    let storage = Storage::new(
        "local",
        [
            ("memory".into(), Disk::memory()),
            ("local".into(), Disk::local(assets.path()).unwrap()),
            ("s3".into(), Disk::s3(minio).unwrap()),
        ],
    )
    .unwrap();
    let i18n = I18nService::new(
        "en",
        [
            ("en".into(), "hello = Hello { $name }".into()),
            ("vi".into(), "hello = Chào { $name }".into()),
        ],
    )
    .unwrap();
    let smtp_port: u16 = std::env::var("P2_SMTP_PORT").unwrap().parse().unwrap();
    let transport = AsyncSmtpTransport::<nest_mail::Tokio1Executor>::builder_dangerous("127.0.0.1")
        .port(smtp_port)
        .build();
    let mail = MailService::new("orders@example.test".parse().unwrap(), transport);
    let mut meta = ModuleMetadata::new::<App>("P2UtilityDemo");
    meta.controllers.push(LocaleController::provider());
    meta.imports.extend([
        StorageModule::for_root(storage),
        I18nModule::for_root(i18n),
        MailModule::for_root(mail),
    ]);
    let app = nest_platform_hyper::create(
        &ModuleDefinition::static_module(meta),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let i18n = app
        .get(&InjectionToken::of::<I18nService>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<I18nService>()
        .unwrap();
    app.useGlobalInterceptors(vec![i18n.interceptor()]);
    let base = format!(
        "http://{}",
        app.listenWithHost(0, "127.0.0.1").await.unwrap()
    );
    let (vi, en) = tokio::join!(
        client
            .get(format!("{base}/locale"))
            .header("accept-language", "vi-VN;q=0.9,en;q=0.8")
            .send(),
        client
            .get(format!("{base}/locale"))
            .header("accept-language", "fr;q=1")
            .send()
    );
    let vi: Value = vi.unwrap().json().await.unwrap();
    let en: Value = en.unwrap().json().await.unwrap();
    assert!(vi["message"].as_str().unwrap().contains("Chào"));
    assert_eq!(vi["locale"], "vi");
    assert_eq!(en["locale"], "en");

    let storage = app
        .get(&InjectionToken::of::<Storage>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Storage>()
        .unwrap();
    let local = storage.disk(None).unwrap();
    let memory = storage.disk(Some("memory")).unwrap();
    let s3 = storage.disk(Some("s3")).unwrap();
    let data = bytes::Bytes::from_static(b"order-data");
    let (a, b, c) = tokio::join!(
        local.put("orders/file.txt", data.clone()),
        memory.put("orders/file.txt", data.clone()),
        s3.put("orders/file.txt", data.clone())
    );
    a.unwrap();
    b.unwrap();
    c.unwrap();
    assert_eq!(
        local.get_range("orders/file.txt", 0..5).await.unwrap(),
        bytes::Bytes::from_static(b"order")
    );
    assert_eq!(
        memory
            .get("orders/file.txt")
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap(),
        data
    );
    let signed = s3
        .signed_get("orders/file.txt", Duration::from_secs(40))
        .await
        .unwrap();
    assert_eq!(
        client
            .get(signed)
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .bytes()
            .await
            .unwrap(),
        data
    );
    let mut upload = s3.begin_upload("orders/multipart.txt").await.unwrap();
    upload.write(b"part one");
    upload.write(b", part two");
    upload.finish().await.unwrap();
    assert_eq!(
        s3.get("orders/multipart.txt")
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap(),
        bytes::Bytes::from_static(b"part one, part two")
    );

    let mail = app
        .get(&InjectionToken::of::<MailService>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<MailService>()
        .unwrap();
    let html = mail
        .render_html("<p>{{ customer }}</p>", json!({"customer":"<Ada>"}))
        .unwrap();
    assert!(html.contains("&lt;Ada&gt;"));
    mail.send(SendMail {
        to: vec!["customer@example.test".parse().unwrap()],
        subject: "P2 order".into(),
        text: Some("Order complete".into()),
        html: Some(html),
    })
    .await
    .unwrap();
    let mailpit = std::env::var("P2_MAILPIT_URL").unwrap();
    let list: Value = client
        .get(format!("{mailpit}/api/v1/messages"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = list["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["Subject"] == "P2 order")
        .unwrap()["ID"]
        .as_str()
        .unwrap();
    let envelope: Value = client
        .get(format!("{mailpit}/api/v1/message/{id}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(envelope["HTML"].as_str().unwrap().contains("&lt;Ada&gt;"));
    assert!(
        envelope["Text"]
            .as_str()
            .unwrap()
            .contains("Order complete")
    );
    app.close().await.unwrap();
}

const HOOK_SECRET: &str = "whsec_YWJjZGVmZ2hpamtsbW5vcHFyc3R1dnd4eXowMTIzNDU=";

struct HookFixture {
    pg: PgExecutor,
    inbox: OutboxInboxService,
    signer: WebhookSigner,
    accepted: AtomicUsize,
    attempts: AtomicUsize,
}

struct WebhookController(Arc<HookFixture>);

#[Controller("webhook")]
impl WebhookController {
    #[Inject]
    fn new(fixture: Arc<HookFixture>) -> Self {
        Self(fixture)
    }

    #[Post("/")]
    #[HttpCode(200)]
    async fn receive(&self, #[Req] request: Arc<HttpRequest>) -> Result<Json<Value>, HttpError> {
        let incoming = self
            .0
            .signer
            .verify_request(&request)
            .map_err(|_| HttpError::new(401, "invalid webhook"))?;
        if self.0.attempts.fetch_add(1, Ordering::SeqCst) == 0 {
            return Err(HttpError::new(503, "retry"));
        }
        let mut tx = self
            .0
            .pg
            .begin(Default::default())
            .await
            .map_err(|error| HttpError::new(500, error.to_string()))?;
        let fresh = incoming
            .record_postgres(&self.0.inbox, &mut tx, "p2")
            .await
            .map_err(|error| HttpError::new(500, error.to_string()))?;
        tx.commit()
            .await
            .map_err(|error| HttpError::new(500, error.to_string()))?;
        if fresh {
            self.0.accepted.fetch_add(1, Ordering::SeqCst);
        }
        Ok(Json(json!({"fresh":fresh})))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL from the P2 Docker runner"]
async fn signed_webhook_retries_http_and_consumer_deduplicates() {
    let pg = PgExecutor::connect(&std::env::var("P2_POSTGRES_URL").unwrap(), 4)
        .await
        .unwrap();
    StoreSchema::new("p2_hooks", nest_outbox::outbox_schemas::POSTGRES_MIGRATIONS)
        .unwrap()
        .migrate(&pg)
        .await
        .unwrap();
    let fixture = Arc::new(HookFixture {
        pg: pg.clone(),
        inbox: OutboxInboxService::postgres("p2_hooks").unwrap(),
        signer: WebhookSigner::new(HOOK_SECRET).unwrap(),
        accepted: AtomicUsize::new(0),
        attempts: AtomicUsize::new(0),
    });
    let mut meta = ModuleMetadata::new::<App>("WebhookDemo");
    meta.controllers.push(WebhookController::provider());
    meta.providers.push(NativeProvider::value(
        InjectionToken::of::<HookFixture>(),
        "HookFixture",
        fixture.clone(),
    ));
    let app = nest_platform_hyper::create(
        &ModuleDefinition::static_module(meta),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let mut parser = app.getBodyParserOptions();
    parser.rawBody = true;
    app.useBodyParser(parser).unwrap();
    let url = format!(
        "http://{}/webhook",
        app.listenWithHost(0, "127.0.0.1").await.unwrap()
    );
    let service = WebhooksService::new(
        Duration::from_secs(2),
        [(
            "orders".into(),
            WebhookEndpoint::new(&url, WebhookSigner::new(HOOK_SECRET).unwrap()).unwrap(),
        )],
    )
    .unwrap();
    let store = PostgresOutboxStore::new(pg.clone(), "p2_hooks").unwrap();
    let payload = service
        .enqueue_payload("orders", "order:42", "order.created", json!({"order":42}))
        .unwrap();
    let mut tx = pg.begin(Default::default()).await.unwrap();
    let id = store
        .enqueue(&mut tx, service.outbox_message(&payload).unwrap())
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let relay = OutboxRelay::new(OutboxStore::Postgres(store), Duration::from_secs(3));
    let retry = OutboxRetry {
        attempts: NonZeroU32::new(3).unwrap(),
        delay: Duration::ZERO,
        max_delay: Duration::ZERO,
    };
    assert_eq!(
        service.deliver_once(&relay, retry).await.unwrap(),
        Delivery::Rescheduled(id)
    );
    assert_eq!(
        service.deliver_once(&relay, retry).await.unwrap(),
        Delivery::Published(id)
    );
    service
        .deliver("orders", "order:42", &payload["event"])
        .await
        .unwrap();
    assert_eq!(fixture.accepted.load(Ordering::SeqCst), 1);
    let spoof = reqwest::Client::new()
        .post(&url)
        .header("content-type", "application/json")
        .body("{}")
        .send()
        .await
        .unwrap();
    assert_eq!(spoof.status(), 401);
    app.close().await.unwrap();
}
