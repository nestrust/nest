//! Native source contracts for R8. Execution deferred to local Cargo regression.
use nest_core::adapters::{HttpRequest, HttpValue, MemoryHttpAdapter};
use nest_core::application_config::{
    ApplicationConfig, ExcludeRouteMetadata, GlobalPrefixOptions, VersioningOptions, VersioningType,
};
use nest_core::guards::guards_consumer::Guard;
use nest_core::helpers::interfaces::ParamMetadata;
use nest_core::injector::instance_wrapper::{ContextId, InjectionToken, Instance};
use nest_core::interceptors::interceptors_consumer::{
    CallHandler, InterceptorsConsumer, NestInterceptor,
};
use nest_core::interfaces::module_definition_interface::{NativeInjectable, NativeModule};
use nest_core::middleware::{RouteInfo, route_info_path_extractor::RouteInfoPathExtractor};
use nest_core::pipes::{RouteParamtypes, pipes_consumer::PipeTransform};
use nest_core::router::{
    interfaces::route_path_metadata_interface::RoutePathMetadata,
    route_path_factory::RoutePathFactory,
};
use nest_core::{
    CallHandlerWithArgs, Controller, ExternalContextCreator, ExternalContextDefinition,
    ExternalEnhancers, Module, ModuleRef, NativeResultStream, NestFactory, NestFactoryOptions,
};
use std::{any::TypeId, sync::Arc};

fn options(strategy: VersioningType) -> VersioningOptions {
    VersioningOptions {
        strategy,
        defaultVersion: vec![],
    }
}
#[derive(Default)]
struct Versioned;
#[Controller(path = "version", version = "base")]
impl Versioned {
    #[Get("stacked")]
    #[Version("outer")]
    #[Version("inner")]
    fn stacked(&self) -> String {
        "stacked".into()
    }
    #[Get("empty")]
    #[Version([])]
    fn empty(&self) -> String {
        "empty".into()
    }
    #[Get("list")]
    #[Version(["1", neutral, "1", neutral, "2"])]
    fn list(&self) -> String {
        "list".into()
    }
}
#[derive(Default)]
struct DefaultVersion;
#[Controller("default")]
impl DefaultVersion {
    #[Get]
    fn index(&self) -> String {
        "default".into()
    }
}
#[Module(controllers = [Versioned, DefaultVersion])]
#[derive(Default)]
struct VersionRoot;
#[tokio::test]
async fn uri_version_stacked_empty_deduplicated_and_neutral_default() {
    let app = NestFactory::create(
        &VersionRoot::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    app.enableVersioningWithDefault(
        options(VersioningType::Uri),
        vec![None, Some("2".into()), None, Some("2".into())],
    );
    assert_eq!(
        app.getConfig().getVersioningWithDefault().unwrap().1,
        Some(vec![None, Some("2".into())])
    );
    for path in [
        "/vouter/version/stacked",
        "/v1/version/list",
        "/version/list",
        "/v2/version/list",
        "/default",
        "/v2/default",
    ] {
        assert_eq!(
            app.dispatch(HttpRequest::new("GET", path))
                .await
                .unwrap()
                .status,
            Some(200),
            "{path}"
        );
    }
    for path in [
        "/vinner/version/stacked",
        "/vbase/version/stacked",
        "/vbase/version/empty",
        "/version/empty",
        "/v1/default",
    ] {
        assert_eq!(
            app.dispatch(HttpRequest::new("GET", path))
                .await
                .unwrap()
                .status,
            Some(404),
            "{path}"
        );
    }
    app.close().await.unwrap();
}
#[tokio::test]
async fn neutral_header_default_and_empty_versions_are_distinct() {
    let app = NestFactory::create(
        &VersionRoot::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    app.enableVersioningWithDefault(
        options(VersioningType::Header("x-version".into())),
        vec![None],
    );
    for version in [None, Some("any")] {
        let mut req = HttpRequest::new("GET", "/default");
        if let Some(version) = version {
            req.setHeader("x-version", version);
        }
        assert_eq!(app.dispatch(req).await.unwrap().status, Some(200));
        let mut req = HttpRequest::new("GET", "/version/empty");
        if let Some(version) = version {
            req.setHeader("x-version", version);
        }
        assert_eq!(app.dispatch(req).await.unwrap().status, Some(404));
    }
    app.close().await.unwrap();
}
#[test]
fn typed_default_snapshot_resets_and_middleware_mounts_versions() {
    let config = Arc::new(ApplicationConfig::default());
    config.setGlobalPrefix("api");
    config.enableVersioningWithDefault(
        options(VersioningType::UriPrefix(Some("r".into()))),
        vec![None, Some("1".into()), None, Some("1".into())],
    );
    let extractor = RouteInfoPathExtractor::new(config.clone());
    assert_eq!(
        extractor.extractPathFrom(&RouteInfo::new("things", Some("GET"))),
        ["/api/things", "/api/r1/things"]
    );
    config.enableVersioningWithDefault(options(VersioningType::Uri), vec![]);
    assert_eq!(config.getVersioningWithDefault().unwrap().1, Some(vec![]));
    config.enableVersioning(options(VersioningType::Uri));
    assert_eq!(config.getVersioningWithDefault().unwrap().1, None);
    config.enableVersioning(VersioningOptions {
        strategy: VersioningType::Uri,
        defaultVersion: vec!["2".into(), "2".into()],
    });
    assert_eq!(
        config.getVersioningWithDefault().unwrap().1,
        Some(vec![Some("2".into())])
    );
}
fn shared_guard() -> Guard {
    Arc::new(|host| Box::pin(async move { Ok(host.getType() != "ws") }))
}
fn method_guard() -> Guard {
    Arc::new(|host| {
        Box::pin(async move {
            Ok(host.getType() != "rpc"
                || host.getTypedArg::<HttpValue>(0).as_deref() != Some(&HttpValue::from("denied")))
        })
    })
}
fn decorate(value: &Instance, tag: &str) -> Result<Instance, String> {
    let Some(HttpValue::String(text)) = value.downcast_ref::<HttpValue>() else {
        return Err("string expected".into());
    };
    Ok(Arc::new(HttpValue::String(format!("{text}:{tag}"))) as Instance)
}
fn mark_pipe(tag: &'static str) -> PipeTransform {
    Arc::new(move |value, _| Box::pin(async move { decorate(&value, tag) }))
}
fn mark_interceptor(tag: &'static str) -> NestInterceptor {
    Arc::new(move |_, next| Box::pin(async move { decorate(&next().await?, tag) }))
}
#[derive(Default)]
struct Dual;
#[Controller(path = "dual", guards = [shared_guard()], pipes = [mark_pipe("class-pipe")], interceptors = [mark_interceptor("class-interceptor")])]
impl Dual {
    #[Post("run")]
    #[UseGuards(method_guard())]
    #[UsePipes(mark_pipe("method-pipe"))]
    #[UseInterceptors(mark_interceptor("method-interceptor"))]
    fn run(&self, #[Body] value: String) -> String {
        value
    }
}
#[Module(controllers = [Dual])]
#[derive(Default)]
struct DualRoot;
#[tokio::test]
async fn same_http_method_reuses_class_and_method_enhancers_in_rpc() {
    // No external-only method or external_* option is needed to retain the
    // shared metadata. Graph references must not double merely because a
    // transport can bind the same method.
    let provider = Dual::provider();
    assert_eq!(provider.enhancer_references.len(), 6);
    assert!(provider.external_enhancers[0].methods.contains_key("run"));
    let expected =
        HttpValue::from("value:class-pipe:method-pipe:method-interceptor:class-interceptor");
    let app = NestFactory::create(
        &DualRoot::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    let mut req = HttpRequest::new("POST", "/dual/run");
    req.body = HttpValue::from("value");
    assert_eq!(
        app.dispatch(req)
            .await
            .unwrap()
            .body
            .unwrap()
            .downcast_ref::<HttpValue>(),
        Some(&expected)
    );
    app.close().await.unwrap();
    let app = NestFactory::createApplicationContext(
        &DualRoot::definition(),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let creator = ExternalContextCreator::new(app.container());
    let key = app.selectedModuleKey();
    let module = app.container().getModuleByKey(&key).unwrap();
    let host = InjectionToken::of::<Dual>();
    let context = ContextId::new();
    ModuleRef::new(app.container(), &module)
        .resolveController(&host, &context)
        .await
        .unwrap();
    let factory: nest_core::helpers::context_utils::CustomParamFactory = Arc::new(
        |_, host: nest_core::helpers::execution_context_host::ExecutionContextHost| {
            Box::pin(async move {
                host.getArgByIndex(0)
                    .cloned()
                    .ok_or_else(|| "missing value".to_owned())
            }) as nest_core::pipes::pipes_consumer::PipeFuture
        },
    );
    let params = [(
        0,
        ParamMetadata {
            index: 0,
            kind: RouteParamtypes::Custom,
            data: None,
            metatype: Some(TypeId::of::<String>()),
            pipes: vec![],
            schema: None,
            factory: Some(factory),
        },
    )]
    .into_iter()
    .collect();
    let definition = ExternalContextDefinition {
        controller: TypeId::of::<Dual>(),
        methodName: "run".into(),
        contextType: "rpc".into(),
        metadataKey: "rpc:args".into(),
        parameters: params,
        paramsFactory: None,
        enhancers: ExternalEnhancers::default(),
        options: Default::default(),
    };
    let callback: CallHandlerWithArgs =
        Arc::new(|mut values| Box::pin(async move { Ok(values.remove(0)) }));
    let handler = creator
        .createForHostInContext(
            definition.clone(),
            callback.clone(),
            &key,
            &host,
            &context,
            false,
        )
        .await
        .unwrap();
    assert_eq!(
        handler(vec![Arc::new(HttpValue::from("value"))])
            .await
            .unwrap()
            .downcast_ref::<HttpValue>(),
        Some(&expected)
    );
    assert_eq!(
        handler(vec![Arc::new(HttpValue::from("denied"))])
            .await
            .err()
            .unwrap()
            .status(),
        403
    );
    let mut ws = definition;
    ws.contextType = "ws".into();
    let handler = creator
        .createForHostInContext(ws, callback, &key, &host, &context, false)
        .await
        .unwrap();
    assert_eq!(
        handler(vec![Arc::new(HttpValue::from("value"))])
            .await
            .err()
            .unwrap()
            .status(),
        403
    );
    app.close(None).await.unwrap();
}
#[test]
fn version_path_factory_tracks_exact_version_prefix_and_configured_methods() {
    let config = Arc::new(ApplicationConfig::default());
    let factory = RoutePathFactory::new(config.clone());
    let info = |path: &str, method: Option<&str>| ExcludeRouteMetadata {
        path: path.into(),
        method: method.map(str::to_owned),
    };
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: vec![info("metrics", None), info("v1/metrics", Some("GET"))],
    });
    let m = RoutePathMetadata {
        ctrlPath: vec!["v1/metrics".into()],
        methodPath: vec!["/".into()],
        globalPrefix: "api".into(),
        controllerVersion: Some(vec![None, Some("1".into())]),
        versioningOptions: Some(options(VersioningType::Uri)),
        ..Default::default()
    };
    assert_eq!(
        factory.create(&m, Some("GET")),
        ["/v1/metrics", "/v1/v1/metrics"]
    );
    assert_eq!(
        factory.create(&m, Some("POST")),
        ["/api/v1/metrics", "/api/v1/v1/metrics"]
    );
    assert_eq!(
        factory.getExcludedRoutePaths(),
        [
            info("metrics", None),
            info("v1/metrics", Some("GET")),
            info("/v1/v1/metrics", Some("GET"))
        ]
    );
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: vec![info("v1/metrics", Some("GET"))],
    });
    assert_eq!(
        factory.getExcludedRoutePaths(),
        [info("v1/metrics", Some("GET"))]
    );
    assert_eq!(
        factory.create(&m, Some("GET")),
        ["/v1/metrics", "/v1/v1/metrics"]
    );
    assert_eq!(
        factory.getExcludedRoutePaths(),
        [
            info("v1/metrics", Some("GET")),
            info("/v1/v1/metrics", Some("GET"))
        ],
    );
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: vec![info("metrics", None)],
    });
    assert_eq!(
        factory.create(&m, Some("GET")),
        ["/api/v1/metrics", "/api/v1/v1/metrics"]
    );
}
#[test]
fn path_factory_tracks_wildcard_multiple_versions_and_ignores_log_pass() {
    let config = Arc::new(ApplicationConfig::default());
    let versioning = options(VersioningType::Uri);
    config.enableVersioning(versioning.clone());
    config.setGlobalPrefixOptions(GlobalPrefixOptions {
        exclude: vec![ExcludeRouteMetadata {
            path: "hello/{*splat}".into(),
            method: None,
        }],
    });
    let factory = RoutePathFactory::new(config);
    let mut m = RoutePathMetadata {
        ctrlPath: vec!["hello/async".into()],
        globalPrefix: "api".into(),
        controllerVersion: Some(vec![Some("1".into()), Some("10".into())]),
        versioningOptions: Some(versioning),
        ..Default::default()
    };
    assert_eq!(
        factory.create(&m, Some("GET")),
        ["/v1/hello/async", "/v10/hello/async"]
    );
    assert_eq!(
        factory.create(&m, Some("POST")),
        ["/v1/hello/async", "/v10/hello/async"]
    );
    m.versioningOptions = None;
    assert_eq!(factory.create(&m, Some("GET")), ["/hello/async"]);
    assert_eq!(
        factory
            .getExcludedRoutePaths()
            .iter()
            .map(|r| r.path.as_str())
            .collect::<Vec<_>>(),
        ["/v1/hello/{*splat}", "/v10/hello/{*splat}"]
    );
}
#[tokio::test]
async fn native_interceptor_future_is_lazy_and_stream_flattens_once() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let count = Arc::new(AtomicUsize::new(0));
    let count_next = count.clone();
    let next: CallHandler = Arc::new(move || {
        count_next.fetch_add(1, Ordering::SeqCst);
        Box::pin(async {
            Ok(Arc::new(NativeResultStream::fromValues([
                Arc::new(1u32) as Instance,
                Arc::new(2u32) as Instance,
            ])) as Instance)
        })
    });
    let lazy: NestInterceptor = Arc::new(|_, next| {
        Box::pin(async move { Ok(Arc::new(NativeResultStream::defer(next)) as Instance) })
    });
    let consumer = InterceptorsConsumer;
    let future = consumer.intercept(vec![lazy], vec![], None, None, next, Some("rpc"));
    assert_eq!(count.load(Ordering::SeqCst), 0);
    let value = future.await.unwrap();
    assert_eq!(count.load(Ordering::SeqCst), 0);
    let result = value
        .downcast_ref::<NativeResultStream>()
        .unwrap()
        .lastValue()
        .await
        .unwrap();
    assert_eq!(result.downcast_ref::<u32>(), Some(&2));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
#[test]
fn route_path_factory_exclusion_matrix_and_prefix_options() {
    let config = Arc::new(ApplicationConfig::default());
    let info = |path: &str, method: Option<&str>| ExcludeRouteMetadata {
        path: path.into(),
        method: method.map(str::to_owned),
    };
    let factory = |routes: Vec<ExcludeRouteMetadata>| {
        config.setGlobalPrefixOptions(GlobalPrefixOptions { exclude: routes });
        RoutePathFactory::new(config.clone())
    };
    let meta = |path: &str, versions: Option<Vec<Option<String>>>, strategy: VersioningType| {
        RoutePathMetadata {
            ctrlPath: vec![path.into()],
            globalPrefix: "api".into(),
            controllerVersion: versions,
            versioningOptions: Some(options(strategy)),
            ..Default::default()
        }
    };
    let versions = || Some(vec![Some("1".into()), Some("2".into())]);
    let one = || Some(vec![Some("1".into())]);
    let f = factory(vec![]);
    assert!(!f.isExcludedFromGlobalPrefix("/cats", "GET"));
    f.create(&meta("hello", one(), VersioningType::Uri), Some("GET"));
    assert!(f.getExcludedRoutePaths().is_empty());
    assert!(!factory(vec![info("/random", None)]).isExcludedFromGlobalPrefix("/cats", "GET"));
    let f = factory(vec![info("/cats", None)]);
    assert!(f.isExcludedFromGlobalPrefix("/cats", "GET"));
    assert_eq!(
        f.create(
            &meta(
                "cats",
                Some(vec![Some("1".into()), Some("10".into())]),
                VersioningType::Uri
            ),
            Some("GET")
        ),
        ["/v1/cats", "/v10/cats"]
    );
    let f = factory(vec![info("/cats", Some("GET"))]);
    assert!(f.isExcludedFromGlobalPrefix("/cats", "GET"));
    assert!(!f.isExcludedFromGlobalPrefix("/cats", "POST"));
    assert!(!f.isExcludedFromGlobalPrefix("/dogs", "GET"));
    let f = factory(vec![info("health/", None)]);
    let mut m = meta("health", None, VersioningType::Uri);
    m.methodPath = vec!["/".into()];
    assert_eq!(f.create(&m, Some("GET")), ["/health"]);
    m.ctrlPath = vec!["/".into()];
    m.methodPath = vec!["/health".into()];
    assert_eq!(f.create(&m, Some("GET")), ["/health"]);
    let f = factory(vec![info("hello", None)]);
    f.create(&meta("hello", None, VersioningType::Uri), Some("GET"));
    assert_eq!(f.getExcludedRoutePaths(), [info("hello", None)]);
    let f = factory(vec![info("rawhealth", None)]);
    f.create(&meta("hello", one(), VersioningType::Uri), Some("GET"));
    assert_eq!(f.getExcludedRoutePaths(), [info("rawhealth", None)]);
    let f = factory(vec![info("hello", Some("GET"))]);
    assert_eq!(
        f.create(&meta("hello", one(), VersioningType::Uri), Some("GET")),
        ["/v1/hello"]
    );
    assert_eq!(f.getExcludedRoutePaths(), [info("/v1/hello", Some("GET"))]);
    let f = factory(vec![info("hello", None)]);
    for method in ["GET", "POST"] {
        f.create(
            &meta("hello", versions(), VersioningType::Uri),
            Some(method),
        );
    }
    assert_eq!(
        f.getExcludedRoutePaths(),
        [info("/v1/hello", None), info("/v2/hello", None)]
    );
    let f = factory(vec![info("hello", None)]);
    f.create(
        &meta(
            "hello",
            Some(vec![Some("1".into()), None]),
            VersioningType::Uri,
        ),
        Some("GET"),
    );
    assert_eq!(
        f.getExcludedRoutePaths(),
        [info("/v1/hello", None), info("hello", None)]
    );
    let f = factory(vec![info("hello", None)]);
    f.create(
        &meta("hello", one(), VersioningType::UriPrefix(None)),
        Some("GET"),
    );
    f.create(
        &meta(
            "hello",
            Some(vec![Some("2".into())]),
            VersioningType::UriPrefix(Some("ver".into())),
        ),
        Some("GET"),
    );
    assert_eq!(
        f.getExcludedRoutePaths(),
        [info("/1/hello", None), info("/ver2/hello", None)]
    );
    let f = factory(vec![info("hello", None)]);
    f.create(
        &meta("hello", one(), VersioningType::Header("x-version".into())),
        Some("GET"),
    );
    assert_eq!(f.getExcludedRoutePaths(), [info("hello", None)]);
    for (strategy, expected) in [
        (VersioningType::UriPrefix(None), ""),
        (VersioningType::Uri, "v"),
        (VersioningType::UriPrefix(Some("test".into())), "test"),
        (VersioningType::Header("x".into()), "v"),
    ] {
        assert_eq!(f.getVersionPrefix(&meta("hello", None, strategy)), expected);
    }
}
