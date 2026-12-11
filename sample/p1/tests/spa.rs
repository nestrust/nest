use std::{path::PathBuf, sync::Arc};

use nest_core::{
    Controller, HttpError, NestFactoryOptions,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeInjectable},
};
use nest_p1_adapters::{
    ServeStaticModule,
    serve_static::{RenderPath, ServeStaticModuleOptions, ServeStaticOptions, StaticIndexOption},
};

#[derive(Default)]
struct App;

#[derive(Default)]
struct Portal;

#[Controller("portal")]
impl Portal {
    #[Get("api/status")]
    fn status(&self) -> &'static str {
        "up"
    }

    #[Get("records/missing")]
    fn missing_record(&self) -> Result<&'static str, HttpError> {
        Err(HttpError::new(404, "Record is missing"))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn static_spa_render_paths_excludes_prefixes_and_async_transform() {
    let mut root = ModuleMetadata::new::<App>("ServeStaticParity");
    root.controllers.push(Portal::provider());
    let app = nest_platform_hyper::create(
        &ModuleDefinition::static_module(root),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    app.setGlobalPrefix("app");
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/assets");

    ServeStaticModule::mount(
        &app,
        &ServeStaticModuleOptions {
            rootPath: Some(assets.clone()),
            useGlobalPrefix: true,
            serveRoot: Some("/portal".into()),
            exclude: vec![
                "/app/portal/api/{*rest}".into(),
                "/app/portal/private/:id".into(),
            ],
            serveStaticOptions: Some(ServeStaticOptions {
                index: StaticIndexOption::Files(vec![
                    "missing.html".into(),
                    "alternate.html".into(),
                ]),
                cacheControl: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        },
        "",
    )
    .unwrap();
    ServeStaticModule::mount_with_transform(
        &app,
        &ServeStaticModuleOptions {
            rootPath: Some(assets.clone()),
            serveRoot: Some("/preview".into()),
            renderPath: Some(RenderPath::RegExp(r"^/dashboard(?:/.*)?$".into())),
            ..Default::default()
        },
        "",
        Some(Arc::new(|html, _| {
            Box::pin(async move {
                tokio::task::yield_now().await;
                Ok(html.replace("Static assets on Core and Hyper", "Transformed index"))
            })
        })),
    )
    .unwrap();
    ServeStaticModule::mount(
        &app,
        &ServeStaticModuleOptions {
            rootPath: Some(assets.clone()),
            serveRoot: Some("/reports".into()),
            renderPath: Some(RenderPath::Path("/daily/:year".into())),
            ..Default::default()
        },
        "",
    )
    .unwrap();
    ServeStaticModule::mount(
        &app,
        &ServeStaticModuleOptions {
            rootPath: Some(assets.join("help")),
            serveRoot: Some("/empty".into()),
            ..Default::default()
        },
        "",
    )
    .unwrap();

    let base = format!(
        "http://{}",
        app.listenWithHost(0, "127.0.0.1").await.unwrap()
    );
    let client = reqwest::Client::new();
    let get = |path| client.get(format!("{base}{path}"));
    let route = "/app/portal/orders/12?print=true";
    let (fallback, api, transformed, static_dir) = tokio::join!(
        get(route).send(),
        get("/app/portal/api/status").send(),
        get("/preview/dashboard/responses").send(),
        get("/app/portal/help/").send(),
    );
    let fallback = fallback.unwrap();
    assert_eq!(fallback.status(), 200);
    assert!(
        fallback.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert!(!fallback.headers().contains_key("cache-control"));
    let etag = fallback.headers()["etag"].clone();
    assert!(
        fallback
            .text()
            .await
            .unwrap()
            .contains("Static assets on Core and Hyper")
    );
    assert_eq!(api.unwrap().text().await.unwrap(), "up");
    assert!(
        transformed
            .unwrap()
            .text()
            .await
            .unwrap()
            .contains("Transformed index")
    );
    assert!(
        static_dir
            .unwrap()
            .text()
            .await
            .unwrap()
            .contains("alternate directory index")
    );

    let original = get("/preview/index.html").send().await.unwrap();
    assert!(
        original
            .text()
            .await
            .unwrap()
            .contains("Static assets on Core and Hyper")
    );
    let head = client.head(format!("{base}{route}")).send().await.unwrap();
    assert_eq!(head.status(), 200);
    assert!(
        head.headers()["content-length"]
            .to_str()
            .unwrap()
            .parse::<usize>()
            .unwrap()
            > 0
    );
    assert!(head.bytes().await.unwrap().is_empty());
    let conditional = get(route)
        .header("if-none-match", etag)
        .send()
        .await
        .unwrap();
    assert_eq!(conditional.status(), 304);
    assert_eq!(
        client
            .post(format!("{base}{route}"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );

    for excluded in [
        "/app/portal/api/new?query=yes",
        "/app/portal/private/3",
        "/app/portal-extra/order",
        "/preview/settings",
        "/reports/monthly/2026",
        "/empty/client-route",
    ] {
        assert_eq!(
            get(excluded).send().await.unwrap().status(),
            404,
            "{excluded}"
        );
    }
    assert_eq!(
        get("/reports/daily/2026").send().await.unwrap().status(),
        200
    );
    let explicit = get("/app/portal/records/missing").send().await.unwrap();
    assert_eq!(explicit.status(), 404);
    assert!(explicit.text().await.unwrap().contains("Record is missing"));
    app.close().await.unwrap();
}
