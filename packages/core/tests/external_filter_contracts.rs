//! Native source regression coverage; not executed in the source migration pass.
#![allow(non_snake_case)]
use nest_core::exceptions::{
    base_exception_filter::HttpError,
    external_exceptions_handler::{ExternalFilterFuture, ExternalFilterMetadata},
};
use nest_core::helpers::execution_context_host::ExecutionContextHost;
use nest_core::injector::instance_wrapper::{ContextId, InjectionToken, Instance};
use nest_core::interfaces::module_definition_interface::NativeModule;
use nest_core::{
    CallHandlerWithArgs, ExternalContextCreator, ExternalContextDefinition, ExternalEnhancers,
    ExternalExceptionFilterClass, Injectable, Module, NestFactory, NestFactoryOptions,
};
use std::{
    any::TypeId,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

static BUILDS: AtomicUsize = AtomicUsize::new(0);
struct RequestFilter(Arc<String>);
#[Injectable(scope = REQUEST)]
impl RequestFilter {
    #[Inject]
    fn new(#[Inject("REQUEST")] request: Arc<String>) -> Self {
        BUILDS.fetch_add(1, Ordering::SeqCst);
        Self(request)
    }
}
impl ExternalExceptionFilterClass for RequestFilter {
    fn statuses() -> Vec<u16> {
        vec![400]
    }
    fn catch(self: Arc<Self>, _: HttpError, host: ExecutionContextHost) -> ExternalFilterFuture {
        Box::pin(async move {
            assert_eq!(host.getType(), "rpc");
            Ok(Some(self.0.clone() as Instance))
        })
    }
}
fn fallback() -> ExternalFilterMetadata {
    ExternalFilterMetadata {
        statuses: vec![400],
        func: Arc::new(|_, _| {
            Box::pin(async { Ok(Some(Arc::new("fallback".to_owned()) as Instance)) })
        }),
    }
}
#[derive(Default)]
struct RpcHost;
#[Injectable]
impl RpcHost {
    #[UseFilters(fallback(), Di(RequestFilter))]
    fn handler(&self) {}
}
#[derive(Default)]
#[Module(providers = [RpcHost])]
struct Root;
fn definition() -> ExternalContextDefinition {
    let _handler = RpcHost::handler;
    ExternalContextDefinition {
        controller: TypeId::of::<RpcHost>(),
        methodName: "handler".into(),
        contextType: "rpc".into(),
        metadataKey: "rpc:args".into(),
        parameters: Default::default(),
        paramsFactory: None,
        enhancers: ExternalEnhancers::default(),
        options: Default::default(),
    }
}
fn failure() -> CallHandlerWithArgs {
    Arc::new(|_| {
        Box::pin(async {
            Ok(Arc::new(nest_core::RouteFailure(HttpError::new(400, "bad"))) as Instance)
        })
    })
}

#[derive(Default)]
#[Injectable]
struct DualRpcFilter;

impl ExternalExceptionFilterClass for DualRpcFilter {
    fn catch(self: Arc<Self>, _: HttpError, host: ExecutionContextHost) -> ExternalFilterFuture {
        Box::pin(async move {
            assert_eq!(host.getType(), "rpc");
            Ok(Some(Arc::new("rpc-method".to_owned()) as Instance))
        })
    }
}

fn method_http_filter() -> nest_core::ExceptionFilterMetadata {
    use nest_core::adapters::{AbstractHttpAdapter, HttpValue, MemoryHttpAdapter};

    nest_core::ExceptionFilterMetadata {
        statuses: vec![400],
        func: Arc::new(|_, _, response| {
            Box::pin(async move {
                let body = Arc::new(HttpValue::from("http-method")) as Instance;
                MemoryHttpAdapter.reply(&response, Some(body), Some(422))?;
                Ok(true)
            })
        }),
    }
}

#[derive(Default)]
struct DualTransport;

#[nest_core::Controller("dual")]
impl DualTransport {
    #[Get]
    #[UseFilters(method_http_filter(), external = fallback(), external = Di(DualRpcFilter))]
    fn handler(&self) -> Result<String, HttpError> {
        Err(HttpError::new(400, "bad"))
    }
}

#[derive(Default)]
#[Module(controllers = [DualTransport])]
struct DualRoot;

#[tokio::test]
async fn dual_handler_filters_use_their_declared_transport_and_order() {
    use nest_core::adapters::{HttpRequest, HttpValue, MemoryHttpAdapter};

    let app = NestFactory::create(
        &DualRoot::definition(),
        NestFactoryOptions::default(),
        Arc::new(MemoryHttpAdapter),
    )
    .await
    .unwrap();
    let response = app
        .dispatch(HttpRequest::new("GET", "/dual"))
        .await
        .unwrap();
    assert_eq!(response.status, Some(422));
    assert_eq!(
        response.body.unwrap().downcast_ref::<HttpValue>(),
        Some(&HttpValue::from("http-method")),
    );

    let context = app.getApplicationContext();
    let key = context.selectedModuleKey();
    let module = context.container().getModuleByKey(&key).unwrap();
    let host = InjectionToken::of::<DualTransport>();
    let request = ContextId::new();
    nest_core::ModuleRef::new(context.container(), &module)
        .resolveController(&host, &request)
        .await
        .unwrap();
    let creator = ExternalContextCreator::new(context.container());
    let spec = ExternalContextDefinition {
        controller: TypeId::of::<DualTransport>(),
        ..definition()
    };
    let handler = creator
        .createForHostInContext(spec, failure(), &key, &host, &request, false)
        .await
        .unwrap();
    assert_eq!(
        handler(vec![])
            .await
            .unwrap()
            .downcast_ref::<String>()
            .unwrap(),
        "rpc-method",
    );
    app.close().await.unwrap();
}

#[tokio::test]
async fn absent_external_class_filter_does_not_shadow_or_construct() {
    let app =
        NestFactory::createApplicationContext(&Root::definition(), NestFactoryOptions::default())
            .await
            .unwrap();
    let creator = ExternalContextCreator::new(app.container());
    let module = app.selectedModuleKey();
    let token = InjectionToken::of::<RpcHost>();
    let missing = ContextId::new();
    let before = BUILDS.load(Ordering::SeqCst);
    let handler = creator
        .createForHostInContext(definition(), failure(), &module, &token, &missing, false)
        .await
        .unwrap();
    let result = handler(vec![]).await.unwrap().downcast::<String>().unwrap();
    assert_eq!(&*result, "fallback");
    assert_eq!(BUILDS.load(Ordering::SeqCst), before);
    let context = ContextId::new();
    let request = Arc::new("scope A".to_owned());
    creator
        .registerRequestProvider(request.clone(), &context)
        .unwrap();
    app.resolve(&token, Some(context.clone()), None)
        .await
        .unwrap();
    assert_eq!(BUILDS.load(Ordering::SeqCst), before + 1);
    let handler = creator
        .createForHostInContext(definition(), failure(), &module, &token, &context, false)
        .await
        .unwrap();
    let result = handler(vec![]).await.unwrap().downcast::<String>().unwrap();
    assert!(Arc::ptr_eq(&result, &request));
    assert_eq!(BUILDS.load(Ordering::SeqCst), before + 1);
    app.close(None).await.unwrap();
}
#[tokio::test]
async fn external_filters_inherit_configuration_and_preserve_error_boundary() {
    let container = Arc::new(nest_core::injector::container::NestContainer::default());
    let config = container.applicationConfig();
    let global = ExternalFilterMetadata {
        statuses: vec![500],
        func: Arc::new(|_, host| {
            Box::pin(async move {
                assert_eq!(host.getType(), "rpc");
                assert_eq!(host.getHandler(), Some("handler"));
                Ok(Some(Arc::new("caught".to_owned()) as Instance))
            })
        }),
    };
    config.useGlobalFilters(vec![Arc::new(global)]).unwrap();
    let creator = ExternalContextCreator::new(&container);
    let context = ContextId::new();
    // A custom argument factory fails before the handler callback runs.
    let mut d = definition();
    d.parameters.insert(
        0,
        nest_core::helpers::interfaces::ParamMetadata {
            index: 0,
            kind: nest_core::pipes::params_token_factory::RouteParamtypes::Custom,
            data: None,
            metatype: None,
            pipes: vec![],
            schema: None,
            factory: Some(Arc::new(|_, _| panic!("factory failure"))),
        },
    );
    let callback: CallHandlerWithArgs =
        Arc::new(|_| Box::pin(async { panic!("handler must not run") }));
    let inherited = creator
        .createInContext(d.clone(), callback.clone(), &context, true)
        .await
        .unwrap();
    assert_eq!(
        &*inherited(vec![])
            .await
            .unwrap()
            .downcast::<String>()
            .unwrap(),
        "caught"
    );
    let isolated = creator
        .createInContext(d, callback, &context, false)
        .await
        .unwrap();
    assert_eq!(
        isolated(vec![])
            .await
            .expect_err("unhandled error")
            .status(),
        500
    );
}

static GLOBAL_BUILDS: AtomicUsize = AtomicUsize::new(0);
fn scoped_global_filter() -> nest_core::interfaces::module_definition_interface::NativeProvider {
    use nest_core::injector::{
        instance_wrapper::{NativeConstructor, Provider, Scope},
        module::ProviderRegistration,
    };
    use nest_core::interfaces::module_definition_interface::NativeProvider;
    let mut registration = ProviderRegistration::custom(
        InjectionToken::named(nest_core::APP_FILTER),
        "rpc-global-filter",
        Provider::Factory { inject: vec![] },
    );
    registration.scope = Scope::REQUEST;
    NativeProvider::new(registration).with_constructor(NativeConstructor::sync(vec![], |_| {
        GLOBAL_BUILDS.fetch_add(1, Ordering::SeqCst);
        let filter = ExternalFilterMetadata {
            statuses: vec![400],
            func: Arc::new(|_, _| {
                Box::pin(async { Ok(Some(Arc::new("scoped".to_owned()) as Instance)) })
            }),
        };
        Ok(Arc::new(filter) as Instance)
    }))
}
#[derive(Default)]
#[Module(custom_providers=[scoped_global_filter()])]
struct GlobalRoot;
#[tokio::test]
async fn scoped_global_external_filters_are_initialized_on_context_entry_only() {
    let app = NestFactory::createApplicationContext(
        &GlobalRoot::definition(),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    app.container()
        .applicationConfig()
        .useGlobalFilters(vec![Arc::new(fallback())])
        .unwrap();
    let creator = ExternalContextCreator::new(app.container());
    let before = GLOBAL_BUILDS.load(Ordering::SeqCst);
    let static_handler = creator
        .createInContext(
            definition(),
            failure(),
            &nest_core::injector::constants::STATIC_CONTEXT,
            true,
        )
        .await
        .unwrap();
    assert_eq!(
        &*static_handler(vec![])
            .await
            .unwrap()
            .downcast::<String>()
            .unwrap(),
        "fallback"
    );
    assert_eq!(GLOBAL_BUILDS.load(Ordering::SeqCst), before);
    let context = ContextId::new();
    let handler = creator
        .createInContext(definition(), failure(), &context, true)
        .await
        .unwrap();
    assert_eq!(GLOBAL_BUILDS.load(Ordering::SeqCst), before + 1);
    assert_eq!(
        &*handler(vec![]).await.unwrap().downcast::<String>().unwrap(),
        "scoped"
    );
    assert_eq!(GLOBAL_BUILDS.load(Ordering::SeqCst), before + 1);
    app.close(None).await.unwrap();
}
