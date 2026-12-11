//! Source-level upstream contracts. Runtime execution is deferred to local regression.
use nest_core::adapters::{HttpRequest, MemoryHttpAdapter};
use nest_core::guards::guards_consumer::{Guard, GuardsConsumer};
use nest_core::injector::instance_wrapper::{InjectionToken, Instance};
use nest_core::interfaces::module_definition_interface::{ModuleDefinition, NativeModule};
use nest_core::pipes::{
    RouteParamtypes,
    pipes_consumer::{ArgumentMetadata, PipeTransform, PipesConsumer},
};
use nest_core::router::utils::flattenNestedRoutePaths;
use nest_core::{
    Controller, Module, NestFactory, NestFactoryOptions, NestedRoutes, RouteTreeChild,
    RouteTreeNode, RouterModule,
};
use std::{
    any::TypeId,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

fn token(name: &str) -> InjectionToken {
    InjectionToken::named(name)
}
fn branch(path: &str, name: Option<&str>, children: Vec<RouteTreeChild>) -> RouteTreeNode {
    RouteTreeNode {
        path: path.into(),
        module: name.map(token),
        children,
    }
}
fn leaf(path: &str, name: &str) -> RouteTreeChild {
    RouteTreeChild::Route(branch(path, Some(name), vec![]))
}
fn bare(name: &str) -> RouteTreeChild {
    RouteTreeChild::Module(token(name))
}
fn subtree(path: &str, name: Option<&str>, children: Vec<RouteTreeChild>) -> RouteTreeChild {
    RouteTreeChild::Route(branch(path, name, children))
}
#[test]
fn mixed_route_tree_matches_upstream_order_and_paths_without_mutation() {
    // Same complete tree and ordering assertion as flat-routes.spec.ts.
    let routes = vec![
        branch(
            "/parent",
            Some("ParentModule"),
            vec![
                subtree(
                    "/child",
                    Some("ChildModule"),
                    vec![
                        leaf("/child2", "ChildModule2"),
                        subtree(
                            "/parentchild",
                            Some("ParentChildModule"),
                            vec![subtree(
                                "/childchild",
                                Some("ChildChildModule"),
                                vec![leaf("/child2child", "ChildChildModule2")],
                            )],
                        ),
                    ],
                ),
                subtree(
                    "/child2",
                    None,
                    vec![leaf("child", "ChildModule3"), bare("ChildModule4")],
                ),
                subtree(
                    "child3",
                    None,
                    vec![subtree(
                        "",
                        Some("ChildModule5"),
                        vec![leaf("child", "ChildParentPathModule")],
                    )],
                ),
                subtree("child4", None, vec![leaf("/", "ChildModule6")]),
            ],
        ),
        branch(
            "/v1",
            None,
            vec![bare("AuthModule"), bare("CatsModule"), bare("DogsModule")],
        ),
        branch("/v2", None, vec![bare("AuthModule2"), bare("CatsModule2")]),
        branch("/v3", None, vec![bare("AuthModule3"), bare("CatsModule3")]),
    ];
    let expected = [
        ("ParentModule", "/parent"),
        ("ChildModule", "/parent/child"),
        ("ChildModule2", "/parent/child/child2"),
        ("ParentChildModule", "/parent/child/parentchild"),
        ("ChildChildModule", "/parent/child/parentchild/childchild"),
        (
            "ChildChildModule2",
            "/parent/child/parentchild/childchild/child2child",
        ),
        ("ChildModule4", "/parent/child2"),
        ("ChildModule3", "/parent/child2/child"),
        ("ChildModule5", "/parent/child3"),
        ("ChildParentPathModule", "/parent/child3/child"),
        ("ChildModule6", "/parent/child4"),
        ("AuthModule", "/v1"),
        ("CatsModule", "/v1"),
        ("DogsModule", "/v1"),
        ("AuthModule2", "/v2"),
        ("CatsModule2", "/v2"),
        ("AuthModule3", "/v3"),
        ("CatsModule3", "/v3"),
    ]
    .into_iter()
    .map(|(name, path)| (token(name), path.to_owned()))
    .collect::<Vec<_>>();
    let before = format!("{routes:?}");
    assert_eq!(flattenNestedRoutePaths(&routes), expected);
    assert_eq!(format!("{routes:?}"), before);
    let mounted = RouterModule::new_nested(&routes).unwrap();
    for (name, path) in &expected {
        assert_eq!(mounted.getModulePath(name), Some(path.as_str()));
    }
}

#[derive(Default)]
struct HeaderController;
#[Controller("items")]
impl HeaderController {
    #[Get]
    #[Header("X-Stacked", "outer")]
    #[Header("X-Stacked", "inner")]
    #[Header("X-Direct", || "dynamic")]
    #[Header("X-Legacy", callback = || "legacy".to_owned())]
    fn index(&self) -> String {
        "ok".into()
    }
}
#[Module(controllers = [HeaderController])]
#[derive(Default)]
struct HeaderModule;
fn mounts(path: &str) -> ModuleDefinition {
    let routes: NestedRoutes = vec![RouteTreeNode {
        path: path.into(),
        module: None,
        children: vec![RouteTreeChild::Module(InjectionToken::of::<HeaderModule>())],
    }];
    RouterModule::register_nested(&routes).unwrap()
}
#[Module(imports = [HeaderModule], dynamic_imports = [mounts("admin")])]
#[derive(Default)]
struct AdminRoot;
#[Module(imports = [HeaderModule], dynamic_imports = [mounts("public")])]
#[derive(Default)]
struct PublicRoot;
#[tokio::test]
async fn bare_mount_registration_is_application_local_and_headers_apply_in_upstream_order() {
    let admin = NestFactory::create(
        &AdminRoot::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    let public = NestFactory::create(
        &PublicRoot::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    for (app, own, foreign) in [
        (&admin, "/admin/items", "/public/items"),
        (&public, "/public/items", "/admin/items"),
    ] {
        let res = app.dispatch(HttpRequest::new("GET", own)).await.unwrap();
        assert_eq!(res.status, Some(200));
        assert_eq!(res.headers.get("x-stacked").unwrap(), &["outer"]);
        assert_eq!(res.headers.get("x-direct").unwrap(), &["dynamic"]);
        assert_eq!(res.headers.get("x-legacy").unwrap(), &["legacy"]);
        assert_eq!(
            app.dispatch(HttpRequest::new("GET", foreign))
                .await
                .unwrap()
                .status,
            Some(404)
        );
    }
    admin.close().await.unwrap();
    public.close().await.unwrap();
}

#[tokio::test]
async fn guards_await_direct_and_async_streams_use_last_value_and_short_circuit() {
    let yes: Guard = Arc::new(|_| Box::pin(async { Ok(true) }));
    let direct = GuardsConsumer::fromStream(|_| futures_util::stream::iter([Ok(false), Ok(true)]));
    let async_source = GuardsConsumer::fromAsyncStream(|context| async move {
        assert_eq!(context.getType(), "rpc");
        Ok(futures_util::stream::iter([Ok(true), Ok(false)]))
    });
    let never: Guard = Arc::new(|_| panic!("must not be called"));
    assert!(
        GuardsConsumer
            .tryActivate(&[yes.clone(), direct.clone()], vec![], None, None, None)
            .await
            .unwrap()
    );
    assert!(
        !GuardsConsumer
            .tryActivate(
                &[yes, direct, async_source, never],
                vec![],
                None,
                None,
                Some("rpc")
            )
            .await
            .unwrap()
    );
    let empty =
        GuardsConsumer::fromStream(|_| futures_util::stream::empty::<Result<bool, String>>());
    assert!(
        GuardsConsumer
            .tryActivate(&[empty], vec![], None, None, None)
            .await
            .is_err()
    );
    let failing = GuardsConsumer::fromAsyncStream(|_| async {
        Ok(futures_util::stream::iter([
            Ok(true),
            Err("source failed".into()),
        ]))
    });
    assert_eq!(
        GuardsConsumer
            .tryActivate(&[failing], vec![], None, None, None)
            .await,
        Err("source failed".into())
    );
}
#[tokio::test]
async fn guard_context_identity_and_pick_result() {
    let instance = TypeId::of::<HeaderController>();
    let context =
        GuardsConsumer.createContext(vec![Arc::new(7u32)], Some(instance), Some("index".into()));
    assert_eq!(context.getClass(), Some(instance));
    assert_eq!(context.getHandler(), Some("index"));
    assert_eq!(context.getTypedArg::<u32>(0).as_deref(), Some(&7));
    assert!(
        GuardsConsumer
            .pickResult(Box::pin(async { Ok(true) }))
            .await
            .unwrap()
    );
    let stream = GuardsConsumer::fromStream(|_| futures_util::stream::iter([Ok(false), Ok(true)]));
    assert!(GuardsConsumer.pickResult(stream(context)).await.unwrap());
}
#[tokio::test]
async fn deferred_pipes_preserve_schema_and_metadata_and_reject_without_invoking() {
    let schema: Instance = Arc::new("test-schema".to_owned());
    let calls = Arc::new(AtomicUsize::new(0));
    let metadata = ArgumentMetadata {
        metatype: Some(TypeId::of::<i32>()),
        r#type: RouteParamtypes::Query,
        data: Some("testData".into()),
        schema: Some(schema.clone()),
    };
    let pipes: Vec<PipeTransform> = (0..3).map(|i| {
        let schema = schema.clone(); let calls = calls.clone();
        Arc::new(move |value: Instance, metadata: nest_core::pipes::pipes_consumer::PipeArgumentMetadata| {
            let calls = calls.clone(); let schema = schema.clone();
            Box::pin(async move {
                assert_eq!(calls.fetch_add(1, Ordering::SeqCst), i);
                assert_eq!(metadata.r#type, "query"); assert_eq!(metadata.data.as_deref(), Some("testData"));
                assert_eq!(metadata.metatype, Some(TypeId::of::<i32>()));
                assert!(Arc::ptr_eq(metadata.schema.as_ref().unwrap(), &schema));
                assert_eq!(*value.downcast_ref::<i32>().unwrap(), i as i32);
                Ok(Arc::new(i as i32 + 1) as Instance)
            }) as nest_core::pipes::pipes_consumer::PipeFuture
        }) as PipeTransform
    }).collect();
    let consumer = PipesConsumer::default();
    let result = consumer
        .applyDeferred(
            Box::pin(async { Ok(Arc::new(0i32) as Instance) }),
            metadata.clone(),
            &pipes,
        )
        .await
        .unwrap();
    assert_eq!(*result.downcast::<i32>().unwrap(), 3);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    assert_eq!(
        consumer
            .applyDeferred(Box::pin(async { Err("rejected".into()) }), metadata, &pipes)
            .await
            .err()
            .as_deref(),
        Some("rejected")
    );
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    let missing: PipeTransform = Arc::new(|value, metadata| {
        Box::pin(async move {
            assert!(metadata.schema.is_none());
            Ok(value)
        })
    });
    let result = consumer
        .apply(
            Arc::new(7i32),
            ArgumentMetadata {
                metatype: None,
                r#type: RouteParamtypes::Query,
                data: None,
                schema: None,
            },
            &[missing],
        )
        .await
        .unwrap();
    assert_eq!(*result.downcast::<i32>().unwrap(), 7);
}

#[test]
fn route_params_extract_typed_request_fields_and_preserve_handle_identity() {
    use nest_core::adapters::{HttpResponse, HttpValue, ResponseRef};
    use nest_core::router::route_params_factory::{NextCallback, RouteParamsFactory};
    use std::{collections::BTreeMap, sync::Mutex};
    let mut req = HttpRequest::new("POST", "/");
    let map = BTreeMap::from([("foo".into(), HttpValue::from("bar"))]);
    req.body = HttpValue::Object(map.clone());
    req.params = map.clone();
    req.query = map.clone();
    req.hosts = map.clone();
    req.rawBody = b"{\"foo\":\"bar\"}".to_vec();
    req.setHeader("Foo", "bar");
    req.ip = Some("ip".into());
    req.file = Some(HttpValue::from("file"));
    req.files = Some(HttpValue::from("files"));
    let req = Arc::new(req);
    let res: ResponseRef = Arc::new(Mutex::new(HttpResponse::default()));
    let next: NextCallback = Arc::new(|| {});
    let factory = RouteParamsFactory;
    let raw = |kind, key| {
        factory
            .exchangeKeyForValue(kind, key, &req, &res, &next)
            .unwrap()
    };
    let get = |kind, key| {
        raw(kind, key)
            .downcast::<HttpValue>()
            .unwrap()
            .as_ref()
            .clone()
    };
    use RouteParamtypes::*;
    assert!(Arc::ptr_eq(
        &raw(Request, None).downcast::<HttpRequest>().unwrap(),
        &req
    ));
    assert!(Arc::ptr_eq(
        &raw(Response, None)
            .downcast::<Mutex<HttpResponse>>()
            .unwrap(),
        &res
    ));
    assert!(Arc::ptr_eq(
        raw(Next, None).downcast::<NextCallback>().unwrap().as_ref(),
        &next
    ));
    for kind in [Body, Param, Query, Host, Headers] {
        assert_eq!(get(kind, None), HttpValue::Object(map.clone()));
        assert_eq!(get(kind, Some("foo")), HttpValue::from("bar"));
    }
    assert_eq!(get(Headers, Some("FOO")), HttpValue::from("bar"));
    assert_eq!(get(RawBody, None), HttpValue::Bytes(req.rawBody.clone()));
    assert_eq!(get(Ip, None), HttpValue::from("ip"));
    assert_eq!(get(Session, None), HttpValue::Null);
    req.setSession(HttpValue::from("session"));
    assert_eq!(get(Session, None), HttpValue::from("session"));
    assert_eq!(get(File, None), HttpValue::from("file"));
    assert_eq!(get(Files, None), HttpValue::from("files"));
}

#[test]
fn body_keys_never_read_prototype_members_or_return_falsy_primitives() {
    use nest_core::adapters::{HttpResponse, HttpValue};
    use nest_core::router::route_params_factory::{NextCallback, RouteParamsFactory};
    use std::sync::Mutex;
    let res = Arc::new(Mutex::new(HttpResponse::default()));
    let next: NextCallback = Arc::new(|| {});
    let extract = |body: HttpValue, key: &str| {
        let mut req = HttpRequest::new("POST", "/");
        req.body = body;
        RouteParamsFactory
            .exchangeKeyForValue(
                RouteParamtypes::Body,
                Some(key),
                &Arc::new(req),
                &res,
                &next,
            )
            .unwrap()
            .downcast::<HttpValue>()
            .unwrap()
            .as_ref()
            .clone()
    };
    for (body, key) in [
        (HttpValue::Bytes(vec![120]), "parent"),
        (HttpValue::Array(vec![]), "values"),
        (HttpValue::from("text"), "search"),
        (HttpValue::from(""), "name"),
        (HttpValue::Number(0.0), "name"),
        (HttpValue::Bool(false), "name"),
        (HttpValue::Null, "name"),
    ] {
        assert_eq!(extract(body, key), HttpValue::Null);
    }
    assert_eq!(
        extract(HttpValue::Array(vec![HttpValue::from("a")]), "0"),
        HttpValue::from("a")
    );
    assert_eq!(
        extract(HttpValue::from("text"), "length"),
        HttpValue::Number(4.0)
    );
    assert_eq!(
        extract(HttpValue::Bytes(vec![7]), "0"),
        HttpValue::Number(7.0)
    );
}

#[test]
fn route_cookie_params_use_trusted_values_and_verify_signatures() {
    use nest_core::adapters::{HttpResponse, HttpValue};
    use nest_core::helpers::cookies::cookie_signer::CookieSigner;
    use nest_core::router::route_params_factory::{NextCallback, RouteParamsFactory};
    use std::{collections::BTreeMap, sync::Mutex};
    let res = Arc::new(Mutex::new(HttpResponse::default()));
    let next: NextCallback = Arc::new(|| {});
    let signer = CookieSigner::new("secret").unwrap();
    let factory = RouteParamsFactory;
    let mut req = HttpRequest::new("GET", "/");
    req.setHeader("cookie", "theme=dark; lang=en");
    let extract = |req: &HttpRequest, kind, key, signer: Option<&CookieSigner>| {
        factory
            .exchangeKeyForValueWithSigner(kind, key, &Arc::new(req.clone()), &res, &next, signer)
            .map(|v| v.downcast::<HttpValue>().unwrap().as_ref().clone())
    };
    assert_eq!(
        extract(&req, RouteParamtypes::Cookies, None, None).unwrap(),
        HttpValue::Object(BTreeMap::from([
            ("theme".into(), HttpValue::from("dark")),
            ("lang".into(), HttpValue::from("en"))
        ]))
    );
    assert_eq!(
        extract(&req, RouteParamtypes::Cookies, Some("theme"), None).unwrap(),
        HttpValue::from("dark")
    );
    req.cookies = Some(BTreeMap::from([("theme".into(), "light".into())]));
    assert_eq!(
        extract(&req, RouteParamtypes::Cookies, None, None).unwrap(),
        HttpValue::Object(BTreeMap::from([("theme".into(), HttpValue::from("light"))]))
    );
    req.setHeader(
        "cookie",
        format!("uid={}; forged=s:1.x", signer.sign("42").unwrap()),
    );
    assert_eq!(
        extract(&req, RouteParamtypes::SignedCookies, None, Some(&signer)).unwrap(),
        HttpValue::Object(BTreeMap::from([("uid".into(), HttpValue::from("42"))]))
    );
    assert_eq!(
        extract(
            &req,
            RouteParamtypes::SignedCookies,
            Some("uid"),
            Some(&signer)
        )
        .unwrap(),
        HttpValue::from("42")
    );
    assert_eq!(
        extract(
            &req,
            RouteParamtypes::SignedCookies,
            Some("forged"),
            Some(&signer)
        )
        .unwrap(),
        HttpValue::Null
    );
    assert!(
        extract(&req, RouteParamtypes::SignedCookies, Some("uid"), None)
            .unwrap_err()
            .contains("no cookie secret is configured")
    );
}

#[tokio::test]
async fn native_loaders_preserve_identity_and_convert_failures() {
    use nest_core::helpers::{load_adapter::loadAdapter, optional_require::optionalRequire};
    let calls = AtomicUsize::new(0);
    let data = Arc::new(17u32);
    let result = optionalRequire("native", || {
        calls.fetch_add(1, Ordering::SeqCst);
        std::future::ready(Ok::<_, String>(data.clone()))
    })
    .await
    .unwrap();
    assert!(Arc::ptr_eq(&result, &data));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(
        optionalRequire("missing", || std::future::ready(Err::<(), _>(
            "load failed"
        )))
        .await
        .is_none()
    );
    assert!(
        optionalRequire::<(), String, std::future::Ready<Result<(), String>>>("panic", || panic!(
            "load failed"
        ))
        .await
        .is_none()
    );
    let result = loadAdapter("native-http", "HTTP", || {
        calls.fetch_add(1, Ordering::SeqCst);
        std::future::ready(Ok::<_, String>(data.clone()))
    })
    .await
    .unwrap();
    assert!(Arc::ptr_eq(&result, &data));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let error = loadAdapter("native-http", "HTTP", || {
        std::future::ready(Err::<(), _>("boom"))
    })
    .await
    .unwrap_err();
    assert!(error.contains("No driver (HTTP)"));
    assert!(error.contains("native-http"));
    assert!(error.contains("boom"));
    let error = loadAdapter::<(), String, std::future::Ready<Result<(), String>>>(
        "native-http",
        "HTTP",
        || panic!("secret"),
    )
    .await
    .unwrap_err();
    assert!(error.contains("No driver (HTTP)"));
    assert!(!error.contains("secret"));
}
