use crate::{
    adapters::{AbstractHttpAdapter, HttpRequest, HttpResponse, ResponseRef},
    application_config::ApplicationConfig,
    exceptions::base_exception_filter::HttpError,
    helpers::context_id_factory::{ContextIdFactory, RequestContext},
    middleware::{
        builder::{MiddlewareConfiguration, MiddlewareNext},
        middleware_module::MiddlewareModule,
    },
    nest_application_context::NestApplicationContext,
    router::{
        interfaces::resolved_route_interface::ResolvedRoute,
        router_execution_context::RouterExecutionContext, routes_resolver::RoutesResolver,
    },
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
#[derive(Default)]
struct RouterState {
    manual: Vec<ResolvedRoute>,
    discovered: Option<(Vec<ResolvedRoute>, crate::HttpRouterHooks)>,
    adapterInitialized: bool,
    securityFrozen: bool,
    securityHeadersEnabled: bool,
    csrfEnabled: bool,
    corsRegistered: bool,
    parserBoundary: Option<usize>,
    wsAdapter: Option<Arc<dyn crate::NativeWebSocketAdapter>>,
    wsRegistered: bool,
    wsAccepted: bool,
    wsRegistrationError: Option<String>,
    wsCloseResult: Option<Result<(), String>>,
    externalListener: Option<crate::HttpListenerInfo>,
    directEnhancerSequence: u64,
    adapterBeforeClosed: Option<Result<(), String>>,
    adapterClosed: Option<Result<(), String>>,
}
#[derive(Clone)]
pub struct NestApplication {
    context: NestApplicationContext,
    adapter: Arc<dyn AbstractHttpAdapter>,
    routes: Arc<RoutesResolver>,
    middleware: Arc<MiddlewareModule>,
    routerState: Arc<Mutex<RouterState>>,
    securityHook: Arc<crate::security::http_security_hook::HttpSecurityHook>,
    server: Arc<crate::adapters::http_server::ServerControl>,
    hooks: Arc<crate::adapters::http_hooks::HttpHooks>,
    cors: Arc<std::sync::RwLock<Option<Arc<crate::security::cors::CorsPolicy>>>>,
    bodyParser: Arc<crate::adapters::body_parser::BodyParserRegistry>,
    initLock: Arc<tokio::sync::Mutex<()>>,
    closeLock: Arc<tokio::sync::Mutex<()>>,
    externalListenLock: Arc<tokio::sync::Mutex<()>>,
    externalDispatch: Arc<Mutex<Option<Arc<NestApplication>>>>,
    transports: Arc<crate::interfaces::native_transport_interface::TransportRegistry>,
}
impl NestApplication {
    pub fn new(context: NestApplicationContext, adapter: Arc<dyn AbstractHttpAdapter>) -> Self {
        let logger_container = Arc::downgrade(context.container());
        let routes = Arc::new(
            RoutesResolver::new(context.container().applicationConfig(), adapter.clone())
                .withExceptionLogger(Arc::new(move |message| {
                    if let Some(container) = logger_container.upgrade() {
                        container.logger().log(message);
                    }
                })),
        );
        Self {
            context,
            adapter,
            routes,
            middleware: Arc::new(MiddlewareModule::new()),
            routerState: Arc::new(Mutex::new(RouterState::default())),
            securityHook: Arc::new(Default::default()),
            server: Arc::new(Default::default()),
            hooks: Arc::new(Default::default()),
            cors: Arc::new(Default::default()),
            bodyParser: Arc::new(Default::default()),
            initLock: Arc::new(tokio::sync::Mutex::new(())),
            closeLock: Arc::new(tokio::sync::Mutex::new(())),
            externalListenLock: Arc::new(tokio::sync::Mutex::new(())),
            externalDispatch: Arc::new(Mutex::new(None)),
            transports: Arc::new(Default::default()),
        }
    }
    /// Application-scoped HTTP middleware, including requests that end in 404.
    pub fn useMiddleware(
        &self,
        middleware: Vec<crate::middleware::builder::Middleware>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        let middleware = middleware
            .into_iter()
            .map(|value| self.decorateDirect(value))
            .collect();
        let _state = self.routerState.lock().unwrap();
        self.middleware.useMiddleware(middleware);
        Ok(())
    }
    /// Serve files from an explicitly configured, trusted filesystem root.
    /// Missing assets fall through the normal middleware/route pipeline.
    pub fn useStaticAssets(
        &self,
        root: impl AsRef<std::path::Path>,
        options: crate::adapters::StaticAssetsOptions,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        let middleware = crate::adapters::static_assets::middleware(
            root.as_ref(),
            options,
            self.adapter.clone(),
        )?;
        self.useMiddleware(vec![middleware])
    }
    /// Serve static assets and render the SPA index once the normal router misses.
    pub fn useStaticAssetsWithFallback(
        &self,
        root: impl AsRef<std::path::Path>,
        assets: crate::adapters::StaticAssetsOptions,
        fallback: crate::adapters::StaticAssetsFallbackOptions,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        let (middleware, fallback) = crate::adapters::static_assets::middleware_with_fallback(
            root.as_ref(),
            assets,
            fallback,
            self.adapter.clone(),
        )?;
        self.useMiddleware(vec![middleware])?;
        self.routes
            .addNotFoundFallback(self.decorateDirect(fallback));
        Ok(())
    }
    pub fn enableCors(&self, options: crate::security::cors::CorsOptions) -> Result<(), String> {
        self.context.assertOpen()?;
        let policy = Arc::new(crate::security::cors::CorsPolicy::new(options)?);
        let mut state = self.routerState.lock().unwrap();
        let previous = self.cors.write().unwrap().replace(policy);
        if !state.corsRegistered {
            let cors = self.cors.clone();
            let adapter = self.adapter.clone();
            self.middleware
                .useMiddleware(vec![Arc::new(move |request, response, next| {
                    let policy = cors.read().unwrap().clone();
                    let adapter = adapter.clone();
                    Box::pin(async move {
                        if let Some(policy) = policy
                            && let Some(status) =
                                policy.apply(adapter.as_ref(), &request, &response)?
                        {
                            return adapter
                                .reply(&response, None, Some(status))
                                .map_err(HttpError::Unknown);
                        }
                        next().await
                    })
                })]);
            state.corsRegistered = true;
        }
        drop(state);
        drop(previous);
        Ok(())
    }
    pub fn disableCors(&self) {
        let previous = self.cors.write().unwrap().take();
        drop(previous);
    }
    pub fn useBodyParser(
        &self,
        options: crate::adapters::HttpBodyParserOptions,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.bodyParser.configure(options);
        Ok(())
    }
    pub fn getBodyParserOptions(&self) -> crate::adapters::HttpBodyParserOptions {
        self.bodyParser.options()
    }
    /// Register an exact media type, including application-specific +json formats.
    /// Custom decoders override the built-in parser for that type.
    pub fn registerBodyDecoder(
        &self,
        media_type: &str,
        decoder: crate::adapters::HttpBodyDecoder,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.bodyParser.register(media_type, decoder)
    }
    pub fn removeBodyDecoder(&self, media_type: &str) -> Result<bool, String> {
        self.context.assertOpen()?;
        self.bodyParser.remove(media_type)
    }
    pub(crate) fn bodyParserSnapshot(&self) -> crate::adapters::body_parser::BodyParserSnapshot {
        self.bodyParser.snapshot()
    }
    /// Explicit opt-in; multipart uploads use bounded memory unless storage is configured.
    pub fn enableMultipart(
        &self,
        options: Option<crate::adapters::MultipartOptions>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.bodyParser.multipart(options)
    }
    /// Optional path/field-specific storage selector. Use enableMultipart first.
    /// None restores bounded memory storage; permanent persistence is application-owned.
    pub fn setUploadStorage(
        &self,
        selector: Option<crate::adapters::UploadStorageSelector>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.bodyParser.uploadStorage(selector);
        Ok(())
    }
    /// Opt-in incremental multipart storage. Set rawBody=false to stream directly
    /// from the socket. RawBody/custom decoders/compressed requests retain
    /// their bounded buffered wire-body path.
    pub fn setStreamingUploadStorage(
        &self,
        selector: Option<crate::adapters::StreamingUploadStorageSelector>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.bodyParser.streamingUploadStorage(selector);
        Ok(())
    }
    pub fn enableRequestDecompression(
        &self,
        options: Option<crate::adapters::DecompressionOptions>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.bodyParser.decompression(options)
    }
    /// Opt-in gzip of bounded, non-streaming textual responses. Avoid enabling on
    /// responses that mix secrets and attacker-controlled text (compression side channels).
    pub fn enableCompression(
        &self,
        options: Option<crate::adapters::CompressionOptions>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.bodyParser.compression(options)
    }
    pub fn setOnRequestHook(&self, hook: Option<crate::adapters::RequestHook>) {
        self.hooks.set_request(hook);
    }
    pub fn setOnRouteTriggered(&self, hook: Option<crate::adapters::RouteTriggeredHook>) {
        self.hooks.set_route(hook);
    }
    pub fn getOnRouteTriggered(&self) -> Option<crate::adapters::RouteTriggeredHook> {
        self.hooks.snapshot().route
    }
    pub fn setOnResponsePrepared(&self, hook: Option<crate::adapters::ResponsePreparedHook>) {
        self.hooks.set_response(hook);
    }
    pub fn setOnResponseBodyFinished(
        &self,
        hook: Option<crate::adapters::ResponseBodyFinishedHook>,
    ) {
        self.hooks.set_body_finished(hook);
    }
    pub fn setOnConnectionClosed(&self, hook: Option<crate::adapters::ConnectionClosedHook>) {
        self.hooks.set_connection_closed(hook);
    }
    pub(crate) fn httpHooksSnapshot(&self) -> crate::adapters::http_hooks::HookSnapshot {
        self.hooks.snapshot()
    }
    /// Directly registered callbacks/enhancers use the same safe instance decorator
    /// as DI providers. A different concrete type is never accepted.
    fn decorateDirect<T: Clone + Send + Sync + 'static>(&self, value: T) -> T {
        let Some(decorator) = self
            .context
            .container()
            .contextOptions()
            .instanceDecorator
            .clone()
        else {
            return value;
        };
        let decorate = crate::helpers::safe_instance_decorator::makeSafeInstanceDecorator(
            move |original: crate::injector::instance_wrapper::Instance| {
                let type_id = original.as_ref().type_id();
                let decorated = decorator(original)?;
                if decorated.as_ref().type_id() != type_id {
                    return Err("instanceDecorator returned an incompatible concrete type".into());
                }
                Ok(decorated)
            },
        );
        decorate(Arc::new(value.clone()))
            .downcast::<T>()
            .map(|v| (*v).clone())
            .unwrap_or(value)
    }
    fn assertSecurityFeatureCanBeEnabled(
        &self,
        state: &RouterState,
        csrf: bool,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        let name = if csrf {
            "enableCsrfProtection"
        } else {
            "useSecurityHeaders"
        };
        if !self.adapter.supportsSecurityHook() {
            return Err(format!("HTTP adapter does not support {name}()"));
        }
        if state.securityFrozen || self.context.isInitialized() {
            return Err(format!("{name}() must be called before init()/listen()"));
        }
        if if csrf {
            state.csrfEnabled
        } else {
            state.securityHeadersEnabled
        } {
            return Err(format!("{name}() can only be called once"));
        }
        Ok(())
    }
    /// Called under routerState: insert exactly once at the first feature's registration point.
    fn registerSecurityHook(&self, state: &RouterState) {
        if state.csrfEnabled || state.securityHeadersEnabled {
            return;
        }
        let hook = self.securityHook.clone();
        let adapter = self.adapter.clone();
        let config = self.getConfig();
        self.middleware
            .useMiddleware(vec![Arc::new(move |request, response, next| {
                let (hook, adapter, config) = (hook.clone(), adapter.clone(), config.clone());
                Box::pin(async move {
                    let versioning = config.getVersioning();
                    if let Some(error) = hook
                        .handleWithVersioning(
                            adapter.as_ref(),
                            &request,
                            &response,
                            versioning.as_ref(),
                        )
                        .map_err(HttpError::Unknown)?
                    {
                        return Err(error);
                    }
                    next().await
                })
            })]);
    }
    pub fn useSecurityHeaders(
        &self,
        options: &std::collections::BTreeMap<String, crate::adapters::HttpValue>,
    ) -> Result<(), String> {
        let mut state = self.routerState.lock().unwrap();
        self.assertSecurityFeatureCanBeEnabled(&state, false)?;
        let resolved = crate::security::security_headers::resolveSecurityHeaders(options)
            .map_err(|e| e.to_string())?;
        if resolved
            .removeHeaders
            .iter()
            .any(|name| name.eq_ignore_ascii_case("x-powered-by"))
        {
            self.adapter.disablePoweredBy()?;
        }
        self.securityHook.setHeaders(resolved);
        self.registerSecurityHook(&state);
        state.securityHeadersEnabled = true;
        Ok(())
    }
    pub fn enableCsrfProtection(
        &self,
        options: crate::security::cross_origin_protection::CsrfProtectionOptions,
    ) -> Result<(), String> {
        let mut state = self.routerState.lock().unwrap();
        self.assertSecurityFeatureCanBeEnabled(&state, true)?;
        let protection =
            crate::security::cross_origin_protection::CrossOriginProtection::new(options)?;
        self.securityHook.setCrossOriginProtection(protection);
        self.registerSecurityHook(&state);
        state.csrfEnabled = true;
        Ok(())
    }
    /// Route list is expressed in served paths (use RouteInfoPathExtractor for logical paths).
    /// Version-specific exclusions use the same parser as route selection.
    pub fn enableCsrfProtectionForRoutes(
        &self,
        options: crate::security::cross_origin_protection::CsrfProtectionOptions,
        routes: Vec<crate::middleware::routes_mapper::RouteInfo>,
    ) -> Result<(), String> {
        let mut state = self.routerState.lock().unwrap();
        self.assertSecurityFeatureCanBeEnabled(&state, true)?;
        let protection =
            crate::security::cross_origin_protection::CrossOriginProtection::new(options)?
                .resolveExclusions(routes)?;
        self.securityHook.setCrossOriginProtection(protection);
        self.registerSecurityHook(&state);
        state.csrfEnabled = true;
        Ok(())
    }
    /// Exclusions use logical paths and are resolved at init, not registration time.
    pub fn enableCsrfProtectionForLogicalRoutes(
        &self,
        options: crate::security::cross_origin_protection::CsrfProtectionOptions,
        routes: Vec<crate::middleware::routes_mapper::RouteInfo>,
    ) -> Result<(), String> {
        let mut state = self.routerState.lock().unwrap();
        self.assertSecurityFeatureCanBeEnabled(&state, true)?;
        let protection =
            crate::security::cross_origin_protection::CrossOriginProtection::new(options)?;
        self.securityHook
            .setLogicalCrossOriginProtection(protection, routes)?;
        self.registerSecurityHook(&state);
        state.csrfEnabled = true;
        Ok(())
    }
    /// Per-application signer is passed explicitly, even if the adapter is shared.
    pub fn setCookie(
        &self,
        response: &ResponseRef,
        name: &str,
        value: &str,
        options: &crate::helpers::cookies::serialize_cookie::CookieSerializeOptions,
    ) -> Result<(), String> {
        let signer = self.getConfig().getCookieSigner();
        self.adapter
            .setCookie(response, name, value, options, signer.as_deref())
    }
    pub fn clearCookie(
        &self,
        response: &ResponseRef,
        name: &str,
        options: &crate::helpers::cookies::serialize_cookie::CookieSerializeOptions,
    ) -> Result<(), String> {
        self.adapter.clearCookie(response, name, options)
    }
    /// Register a native application-local engine, not a Node view engine name.
    pub fn setViewEngine(
        &self,
        renderer: crate::router::router_response_controller::ViewRenderer,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.getConfig().setViewRenderer(Some(renderer));
        Ok(())
    }
    /// Store a native WebSocket adapter. As in upstream, changing it after
    /// gateway registration does not rebind gateways that are already registered.
    pub fn useWebSocketAdapter(
        &self,
        adapter: Arc<dyn crate::NativeWebSocketAdapter>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        let state = self.routerState.lock().unwrap();
        let late = state.wsAdapter.is_some() || state.securityFrozen;
        self.getConfig().setIoAdapter(Arc::new(adapter));
        drop(state);
        if late {
            self.context.container().logger().log("useWebSocketAdapter() called after gateway registration began; existing gateways remain bound to their original adapter");
        }
        Ok(())
    }
    pub async fn registerWsModule(&self) -> Result<(), String> {
        let _init = self.initLock.lock().await;
        self.context.assertOpen()?;
        self.register_ws_inner().await
    }
    async fn register_ws_inner(&self) -> Result<(), String> {
        let adapter = {
            let mut state = self.routerState.lock().unwrap();
            if state.wsCloseResult.is_some() {
                return Err("WebSocket transports are closed".into());
            }
            if let Some(error) = &state.wsRegistrationError {
                return Err(error.clone());
            }
            if state.wsRegistered {
                return Ok(());
            }
            let Some(adapter) = self.getConfig().getIoAdapter() else {
                return Ok(());
            };
            let adapter = adapter
                .downcast::<Arc<dyn crate::NativeWebSocketAdapter>>()
                .map_err(|_| {
                    "application IO adapter does not implement NativeWebSocketAdapter".to_owned()
                })?;
            let adapter = (*adapter).clone();
            // Retain even a partially registered driver so close can clean it up.
            state.wsAdapter = Some(adapter.clone());
            adapter
        };
        let result = async {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| adapter.rejectClients()))
                .map_err(|_| "WebSocket rejectClients panicked".to_owned())??;
            crate::helpers::rethrow::invoke_callback(|| {
                adapter.register(self.context.clone(), self.getConfig(), self.adapter.clone())
            })
            .await??;
            Ok::<(), String>(())
        }
        .await;
        let mut state = self.routerState.lock().unwrap();
        state.wsRegistered = result.is_ok();
        state.wsRegistrationError = result.as_ref().err().cloned();
        result
    }
    fn accept_ws_clients(&self) -> Result<(), String> {
        let adapter = {
            let state = self.routerState.lock().unwrap();
            if state.wsAccepted || !state.wsRegistered {
                return Ok(());
            }
            state.wsAdapter.clone()
        };
        if let Some(adapter) = adapter {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| adapter.acceptClients()))
                .map_err(|_| "WebSocket acceptClients panicked".to_owned())??;
            self.routerState.lock().unwrap().wsAccepted = true;
        }
        Ok(())
    }
    async fn close_ws(&self) -> Result<(), String> {
        let adapter = {
            let state = self.routerState.lock().unwrap();
            if let Some(result) = &state.wsCloseResult {
                return result.clone();
            }
            state.wsAdapter.clone()
        };
        let result = if let Some(adapter) = adapter {
            // close() stops accepting clients and releases all registered gateway
            // resources, including a partially registered adapter.
            crate::helpers::rethrow::invoke_callback(|| adapter.close())
                .await
                .and_then(|v| v)
        } else {
            Ok(())
        };
        let mut state = self.routerState.lock().unwrap();
        state.wsAccepted = false;
        state.wsCloseResult = Some(result.clone());
        result
    }
    pub fn getHttpAdapter(&self) -> Arc<dyn AbstractHttpAdapter> {
        self.adapter.clone()
    }
    /// Snapshot of the published HTTP routes, including discovered routes after init.
    pub fn getRoutes(&self) -> Arc<[ResolvedRoute]> {
        self.routes.getRoutes()
    }
    pub fn getApplicationContext(&self) -> &NestApplicationContext {
        &self.context
    }
    pub fn get(
        &self,
        token: &crate::injector::instance_wrapper::InjectionToken,
        options: Option<crate::injector::module_ref::ModuleRefGetOrResolveOpts>,
    ) -> Result<crate::injector::abstract_instance_resolver::InstanceResult, String> {
        self.context.get(token, options)
    }
    pub async fn resolve(
        &self,
        token: &crate::injector::instance_wrapper::InjectionToken,
        context: Option<crate::injector::ContextId>,
        options: Option<crate::injector::module_ref::ModuleRefGetOrResolveOpts>,
    ) -> Result<crate::injector::abstract_instance_resolver::InstanceResult, String> {
        self.context.resolve(token, context, options).await
    }
    pub async fn select(
        &self,
        definition: &crate::interfaces::module_definition_interface::ModuleDefinition,
    ) -> Result<NestApplicationContext, String> {
        self.context.select(definition).await
    }
    pub fn registerRequestByContextId(
        &self,
        request: crate::injector::instance_wrapper::Instance,
        context: &crate::injector::ContextId,
    ) -> Result<(), String> {
        self.context.registerRequestByContextId(request, context)
    }
    pub fn getConfig(&self) -> Arc<ApplicationConfig> {
        self.context.container().applicationConfig()
    }
    /// Application-specific not-found callback. An unsent result falls through to 404 filters.
    pub fn setNotFoundHandler(
        &self,
        handler: Option<crate::router::router_proxy::RouterProxyCallback>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.routes.setNotFoundHandler(handler);
        Ok(())
    }
    /// Optional adapter-level error callback. Falls back to the filter chain if it
    /// returns without a committed response. Never re-enters itself on failure.
    pub fn setErrorHandler(
        &self,
        handler: Option<crate::router::router_proxy::RouterExceptionCallback>,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.routes.setErrorHandler(handler);
        Ok(())
    }
    pub fn registerRouter(&self, routes: Vec<ResolvedRoute>) -> Result<(), String> {
        self.context.assertOpen()?;
        let mut state = self.routerState.lock().unwrap();
        let mut combined = routes.clone();
        let hooks = state.discovered.as_ref().map(|(discovered, hooks)| {
            combined.extend(discovered.iter().cloned());
            hooks
        });
        self.routes.publishRoutes(combined, hooks)?;
        state.manual = routes;
        Ok(())
    }
    /// Register one native HTTP handler without replacing previously registered routes.
    pub fn registerHttpRoute(&self, route: ResolvedRoute) -> Result<(), String> {
        self.context.assertOpen()?;
        let mut state = self.routerState.lock().unwrap();
        let mut manual = state.manual.clone();
        manual.push(route);
        let mut combined = manual.clone();
        let hooks = state.discovered.as_ref().map(|(discovered, hooks)| {
            combined.extend(discovered.iter().cloned());
            hooks
        });
        self.routes.publishRoutes(combined, hooks)?;
        state.manual = manual;
        Ok(())
    }
    pub fn registerMiddleware(&self, module: &str, mut config: Vec<MiddlewareConfiguration>) {
        let caseSensitive = self.adapter.getRouteMatchingOptions().caseSensitive;
        let pathOptions = self.adapter.getSecurityRouteMatchingOptions();
        for entry in &mut config {
            entry.forRoutes = std::mem::take(&mut entry.forRoutes)
                .into_iter()
                .map(|r| {
                    r.withCaseSensitivity(caseSensitive)
                        .withPathOptions(pathOptions)
                })
                .collect();
            entry.exclude = std::mem::take(&mut entry.exclude)
                .into_iter()
                .map(|r| {
                    r.withCaseSensitivity(caseSensitive)
                        .withPathOptions(pathOptions)
                })
                .collect();
        }
        let _state = self.routerState.lock().unwrap();
        self.middleware.registerMiddleware(module, config)
    }
    /// Explicit route refresh after a lazy module load or prefix/versioning change.
    /// Requests keep an immutable route + middleware snapshot until completion.
    pub async fn refreshRoutes(&self) -> Result<(), String> {
        self.init().await?;
        let _init = self.initLock.lock().await;
        self.context.assertOpen()?;
        let _graph = self.context.container().tryGraphRead()?;
        let (discovered, hooks) = self
            .routes
            .resolveModuleRoutesWithHooks(self.context.container())?;
        let configurations = self.middleware.loadMiddlewareConfigurationForMatching(
            self.context.container(),
            &discovered,
            self.adapter.getRouteMatchingOptions().caseSensitive,
            self.adapter.getSecurityRouteMatchingOptions(),
        )?;
        let mut state = self.routerState.lock().unwrap();
        let mut combined = state.manual.clone();
        combined.extend(discovered.clone());
        self.routes.publishRoutes(combined, Some(&hooks))?;
        self.middleware
            .container
            .replaceGeneratedConfigurations(configurations);
        if self.context.container().contextOptions().snapshot {
            self.context
                .container()
                .serializedGraph()
                .replaceHttpEntrypoints(
                    discovered
                        .iter()
                        .filter_map(|r| r.graphEntrypoint.clone())
                        .collect(),
                );
        }
        state.discovered = Some((discovered, hooks));
        Ok(())
    }
    pub async fn init(&self) -> Result<(), String> {
        let ready = {
            let state = self.routerState.lock().unwrap();
            state.adapterInitialized
                && state.discovered.is_some()
                && (!state.wsRegistered || state.wsAccepted)
        };
        if ready && self.context.isInitialized() {
            return self.context.assertOpen();
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let app = self.clone();
            return runtime
                .spawn(async move { app.init_inner().await })
                .await
                .map_err(|e| format!("HTTP initialization task failed: {e}"))?;
        }
        self.init_inner().await
    }
    async fn init_inner(&self) -> Result<(), String> {
        let _init = self.initLock.lock().await;
        self.context.assertOpen()?;
        struct Flush<'a>(&'a NestApplicationContext);
        impl Drop for Flush<'_> {
            fn drop(&mut self) {
                self.0.container().logger().flushLogsIfAutoFlushEnabled();
            }
        }
        let _flush = Flush(&self.context);
        let adapter_initialized = {
            let mut state = self.routerState.lock().unwrap();
            self.securityHook.init(self.getConfig())?;
            state.securityFrozen = true;
            state.adapterInitialized
        };
        if !adapter_initialized {
            crate::helpers::rethrow::invoke_callback(|| self.adapter.init()).await??;
            self.routerState.lock().unwrap().adapterInitialized = true;
        }
        {
            let mut state = self.routerState.lock().unwrap();
            if state.parserBoundary.is_none() {
                state.parserBoundary = Some(self.middleware.globalCount());
            }
        }
        self.register_ws_inner().await?;
        let needsRegistration = self.routerState.lock().unwrap().discovered.is_none();
        if needsRegistration {
            let _graph = self.context.container().tryGraphRead()?;
            let (discovered, hooks) = self
                .routes
                .resolveModuleRoutesWithHooks(self.context.container())?;
            let configurations = self.middleware.loadMiddlewareConfigurationForMatching(
                self.context.container(),
                &discovered,
                self.adapter.getRouteMatchingOptions().caseSensitive,
                self.adapter.getSecurityRouteMatchingOptions(),
            )?;
            let mut state = self.routerState.lock().unwrap();
            if state.discovered.is_none() {
                let mut combined = state.manual.clone();
                combined.extend(discovered.clone());
                self.routes.publishRoutes(combined, Some(&hooks))?;
                if self.context.container().contextOptions().snapshot {
                    self.context
                        .container()
                        .serializedGraph()
                        .replaceHttpEntrypoints(
                            discovered
                                .iter()
                                .filter_map(|r| r.graphEntrypoint.clone())
                                .collect(),
                        );
                }
                self.middleware
                    .container
                    .replaceGeneratedConfigurations(configurations);
                state.discovered = Some((discovered, hooks));
            }
        }
        self.context.init().await?;
        self.accept_ws_clients()
    }
    /// The accept loop owns a dispatch-only clone, not the listener control Arc.
    pub(crate) fn forTransport(&self) -> Self {
        Self {
            server: Arc::new(Default::default()),
            externalDispatch: Arc::new(Mutex::new(None)),
            ..self.clone()
        }
    }
    pub async fn listen(&self, port: u16) -> Result<std::net::SocketAddr, String> {
        self.listenWithHost(port, "0.0.0.0").await
    }
    pub async fn listenWithHost(
        &self,
        port: u16,
        host: &str,
    ) -> Result<std::net::SocketAddr, String> {
        self.listenWithOptions(port, host, Default::default()).await
    }
    pub async fn listenWithOptions(
        &self,
        port: u16,
        host: &str,
        options: crate::adapters::HttpServerOptions,
    ) -> Result<std::net::SocketAddr, String> {
        self.context.assertNotInPreviewMode("listen")?;
        if self.adapter.ownsHttpServer() {
            let info = self
                .listenTargetWithOptions(
                    crate::HttpListenTarget::Tcp {
                        host: host.to_owned(),
                        port,
                    },
                    options,
                )
                .await?;
            return match info.address {
                crate::HttpBoundAddress::Tcp(addr) => Ok(addr),
                crate::HttpBoundAddress::Ipc(_) => {
                    Err("adapter returned an IPC address for a TCP listen request".into())
                }
            };
        }
        if !self.adapter.supportsNetworkTransport() {
            return Err("adapter does not support TCP transport; use NestFactory::createHttp or HyperHttpAdapter".into());
        }
        if tokio::runtime::Handle::try_current().is_err() {
            return Err("listen requires a Tokio runtime with I/O and time enabled".into());
        }
        self.server.listen(self, host, port, options).await
    }
    /// Bind an adapter-owned TCP/TLS or IPC listener. Native Hyper TCP is also supported.
    pub async fn listenTarget(
        &self,
        target: crate::HttpListenTarget,
    ) -> Result<crate::HttpListenerInfo, String> {
        self.listenTargetWithOptions(target, Default::default())
            .await
    }
    pub async fn listenTargetWithOptions(
        &self,
        target: crate::HttpListenTarget,
        options: crate::adapters::HttpServerOptions,
    ) -> Result<crate::HttpListenerInfo, String> {
        self.context.assertNotInPreviewMode("listen")?;
        options.validate()?;
        if !self.adapter.ownsHttpServer() {
            if !self.adapter.supportsNetworkTransport() {
                return Err("this adapter does not support the requested listener target".into());
            }
            if tokio::runtime::Handle::try_current().is_err() {
                return Err("listen requires a Tokio runtime with I/O and time enabled".into());
            }
            return self.server.listenTarget(self, target, options).await;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let app = self.clone();
            return runtime
                .spawn(async move { app.listen_external_inner(target, options).await })
                .await
                .map_err(|e| format!("HTTP listener task failed: {e}"))?;
        }
        self.listen_external_inner(target, options).await
    }
    async fn listen_external_inner(
        &self,
        target: crate::HttpListenTarget,
        options: crate::adapters::HttpServerOptions,
    ) -> Result<crate::HttpListenerInfo, String> {
        self.init().await?;
        let _listen = self.externalListenLock.lock().await;
        self.context.assertOpen()?;
        if self.routerState.lock().unwrap().externalListener.is_some() {
            return Err("HTTP server already listening".into());
        }
        let requested = target.clone();
        // A platform may retain this callback; use a weak dispatcher to avoid
        // an adapter -> application -> adapter ownership cycle.
        // Keep the actual dispatch owner in Core while the listener is active.
        let owner = Arc::new(self.forTransport());
        let weak = Arc::downgrade(&owner);
        let dispatch: crate::HttpDispatch = Arc::new(move |request| {
            let owner = weak.upgrade();
            Box::pin(async move {
                let owner = owner.ok_or("HTTP application has closed")?;
                owner.dispatch(request).await
            })
        });
        let info = crate::helpers::rethrow::invoke_callback(|| {
            self.adapter.listenHttpWithHooks(
                target,
                options,
                dispatch,
                crate::adapters::HttpWireHooks::new(&self.hooks),
            )
        })
        .await??;
        if !matches!(
            (&requested, &info.address),
            (
                crate::HttpListenTarget::Tcp { .. },
                crate::HttpBoundAddress::Tcp(_)
            ) | (
                crate::HttpListenTarget::Ipc(_),
                crate::HttpBoundAddress::Ipc(_)
            )
        ) {
            let _ = crate::helpers::rethrow::invoke_callback(|| self.adapter.close()).await;
            return Err("adapter listener returned an incompatible address type".into());
        }
        let mut state = self.routerState.lock().unwrap();
        state.externalListener = Some(info.clone());
        drop(state);
        *self.externalDispatch.lock().unwrap() = Some(owner);
        self.context
            .container()
            .getHttpAdapterHostRef()
            .set_listening(true);
        Ok(info)
    }
    pub async fn getListenerInfo(&self) -> Option<crate::HttpListenerInfo> {
        if let Some(info) = self.routerState.lock().unwrap().externalListener.clone() {
            return Some(info);
        }
        self.server.listenerInfo().await
    }
    pub fn getPlatformHttpServer(&self) -> Option<crate::injector::instance_wrapper::Instance> {
        self.adapter.underlyingServer()
    }
    /// Native counterpart: TCP listener address; IPC uses getListenerInfo().
    pub async fn getHttpServer(&self) -> Option<std::net::SocketAddr> {
        match self.getListenerInfo().await?.address {
            crate::HttpBoundAddress::Tcp(addr) => Some(addr),
            crate::HttpBoundAddress::Ipc(_) => None,
        }
    }
    pub async fn getUnderlyingHttpServer(&self) -> Option<std::net::SocketAddr> {
        self.getHttpServer().await
    }
    pub async fn getUrl(&self) -> Result<String, String> {
        let info = self
            .getListenerInfo()
            .await
            .ok_or("Call listen() before getUrl()")?;
        let protocol = if info.secure { "https" } else { "http" };
        match info.address {
            crate::HttpBoundAddress::Tcp(addr) => {
                Ok(Self::formatAddress(addr).replacen("http://", &format!("{protocol}://"), 1))
            }
            crate::HttpBoundAddress::Ipc(path) => {
                if cfg!(windows) {
                    Ok(path)
                } else {
                    let encoded = path
                        .bytes()
                        .map(|b| {
                            if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                                (b as char).to_string()
                            } else {
                                format!("%{b:02X}")
                            }
                        })
                        .collect::<String>();
                    Ok(format!("{protocol}+unix://{encoded}"))
                }
            }
        }
    }
    fn formatAddress(mut addr: std::net::SocketAddr) -> String {
        if addr.ip().is_unspecified() {
            addr.set_ip(if addr.is_ipv4() {
                std::net::Ipv4Addr::LOCALHOST.into()
            } else {
                std::net::Ipv6Addr::LOCALHOST.into()
            });
        }
        format!("http://{addr}")
    }
    pub async fn host(&self) -> Option<String> {
        self.getHttpServer().await.map(|addr| addr.ip().to_string())
    }
    pub fn getProtocol(&self) -> &'static str {
        if self
            .routerState
            .lock()
            .unwrap()
            .externalListener
            .as_ref()
            .is_some_and(|info| info.secure)
        {
            "https"
        } else {
            "http"
        }
    }
    /// Connect a separately linked native microservice driver to this DI container.
    pub fn connectMicroservice(
        &self,
        name: impl Into<String>,
        driver: Arc<dyn crate::NativeTransport>,
    ) -> Result<(), String> {
        // Preserve the existing native API (listener registration at start and shared config).
        self.connectMicroserviceWithOptions(
            name,
            driver,
            crate::HybridApplicationOptions {
                inheritAppConfig: true,
                deferInitialization: true,
            },
        )
    }
    /// Equivalent to upstream hybrid application options. No additional DI container.
    pub fn connectMicroserviceWithOptions(
        &self,
        name: impl Into<String>,
        driver: Arc<dyn crate::NativeTransport>,
        options: crate::HybridApplicationOptions,
    ) -> Result<(), String> {
        self.context.assertOpen()?;
        self.transports
            .register(name.into(), driver, &self.context, options)
    }
    pub fn getMicroservices(&self) -> Vec<crate::ConnectedTransport> {
        self.transports.entries()
    }
    pub async fn startAllMicroservices(&self) -> Result<(), String> {
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let app = self.clone();
            return runtime
                .spawn(async move { app.start_all_microservices_inner().await })
                .await
                .map_err(|e| format!("Microservice startup task failed: {e}"))?;
        }
        self.start_all_microservices_inner().await
    }
    async fn start_all_microservices_inner(&self) -> Result<(), String> {
        self.context
            .assertNotInPreviewMode("startAllMicroservices")?;
        // Connected microservices do not own HTTP initialization or shared DI
        // lifecycle hooks. NestApplication::init/listen runs those hooks once.
        self.context.assertOpen()?;
        self.transports.startAll(self.context.clone()).await
    }
    pub async fn close(&self) -> Result<(), String> {
        self.closeWithSignal(None).await
    }
    pub async fn closeWithSignal(&self, signal: Option<String>) -> Result<(), String> {
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let app = self.clone();
            return runtime
                .spawn(async move { app.close_inner(signal).await })
                .await
                .map_err(|e| format!("HTTP shutdown task failed: {e}"))?;
        }
        self.close_inner(signal).await
    }
    async fn close_inner(&self, signal: Option<String>) -> Result<(), String> {
        let _close = self.closeLock.lock().await;
        let _external = self.externalListenLock.lock().await;
        // Stop accepting and drain active transport requests before destroying DI
        // providers. This intentionally strengthens upstream's resource ordering.
        let external = self.transports.closeAll().await;
        // A gateway can own pending HTTP requests, such as Engine.IO long polling.
        // Signal both transports before waiting for either to drain.
        let (transport, ws) = tokio::join!(self.server.stop(), async {
            let _init = self.initLock.lock().await;
            self.close_ws().await
        });
        self.context
            .container()
            .getHttpAdapterHostRef()
            .set_listening(false);
        let _init = self.initLock.lock().await;
        let before = self.prepareAdapterClose().await;
        let lifecycle = self
            .context
            .closeWithDisposer(signal, || self.disposeAdapter())
            .await;
        // Context can already have been closed via a selected view. Still dispose the adapter.
        let disposal = self.disposeAdapter().await;
        self.routerState.lock().unwrap().externalListener = None;
        self.externalDispatch.lock().unwrap().take();
        external
            .and(transport)
            .and(ws)
            .and(before)
            .and(lifecycle)
            .and(disposal)
    }
    async fn prepareAdapterClose(&self) -> Result<(), String> {
        if let Some(result) = self.routerState.lock().unwrap().adapterBeforeClosed.clone() {
            return result;
        }
        let result = crate::helpers::rethrow::invoke_callback(|| self.adapter.beforeClose())
            .await
            .and_then(|v| v);
        self.routerState.lock().unwrap().adapterBeforeClosed = Some(result.clone());
        result
    }
    async fn disposeAdapter(&self) -> Result<(), String> {
        if let Some(result) = self.routerState.lock().unwrap().adapterClosed.clone() {
            return result;
        }
        let result = crate::helpers::rethrow::invoke_callback(|| self.adapter.close())
            .await
            .and_then(|v| v);
        self.routerState.lock().unwrap().adapterClosed = Some(result.clone());
        result
    }
    /// Explicit native signal waiter. No detached signal task retains the app.
    pub async fn waitForShutdownSignal(&self) -> Result<(), String> {
        let name = NestApplicationContext::listenToShutdownSignals().await?;
        self.closeWithSignal(Some(name)).await
    }
    /// Start automatic signal handling. Keep or await the returned future only
    /// if the caller needs the shutdown outcome. Manual close disarms the wait.
    pub fn enableShutdownHooks(
        &self,
        signals: &[crate::hooks::shutdown_signals::ShutdownSignal],
    ) -> Result<impl std::future::Future<Output = Result<(), String>> + Send + use<>, String> {
        let app = self.clone();
        self.context
            .registerShutdownHooks(signals, move |signal| async move {
                app.closeWithSignal(Some(signal)).await
            })
    }
    pub fn useLogger(&self, logger: Option<crate::errors::exception_handler::LogSink>) {
        self.context.useLogger(logger);
    }
    pub fn flushLogs(&self) {
        self.context.flushLogs();
    }
    pub fn flushLogsOnOverride(&self) {
        self.context.flushLogsOnOverride();
    }
    pub fn setGlobalPrefix(&self, prefix: &str) {
        self.getConfig().setGlobalPrefix(prefix)
    }
    pub fn setGlobalPrefixWithOptions(
        &self,
        prefix: &str,
        options: crate::application_config::GlobalPrefixOptions,
    ) {
        self.getConfig().set_global_prefix_config(prefix, options);
    }
    pub fn enableVersioning(&self, options: crate::application_config::VersioningOptions) {
        self.getConfig().enableVersioning(options);
    }
    /// `None` entries represent VERSION_NEUTRAL. The legacy API is unchanged.
    pub fn enableVersioningWithDefault(
        &self,
        options: crate::application_config::VersioningOptions,
        defaults: Vec<Option<String>>,
    ) {
        self.getConfig()
            .enableVersioningWithDefault(options, defaults);
    }
    fn inspectDirectEnhancers(&self, subtype: &str, count: usize) {
        let container = self.context.container();
        if !container.contextOptions().snapshot {
            return;
        }
        let graph = container.serializedGraph();
        let mut state = self.routerState.lock().unwrap();
        for _ in 0..count {
            let id = state.directEnhancerSequence;
            state.directEnhancerSequence += 1;
            graph.insertOrphanedEnhancer(
                crate::inspector::interfaces::extras_interface::OrphanedEnhancerDefinition {
                    subtype: subtype.into(),
                    r#ref: format!("native-direct-{subtype}-{id}"),
                },
            );
        }
    }
    pub fn useGlobalGuards(&self, guards: Vec<crate::guards::guards_consumer::Guard>) {
        let count = guards.len();
        self.getConfig()
            .useGlobalGuards(
                guards
                    .into_iter()
                    .map(|g| {
                        Arc::new(self.decorateDirect(g))
                            as crate::injector::instance_wrapper::Instance
                    })
                    .collect(),
            )
            .expect("typed enhancer registration");
        self.inspectDirectEnhancers("guard", count);
    }
    pub fn useGlobalPipes(&self, pipes: Vec<crate::pipes::pipes_consumer::PipeTransform>) {
        let count = pipes.len();
        self.getConfig()
            .useGlobalPipes(
                pipes
                    .into_iter()
                    .map(|g| {
                        Arc::new(self.decorateDirect(g))
                            as crate::injector::instance_wrapper::Instance
                    })
                    .collect(),
            )
            .expect("typed enhancer registration");
        self.inspectDirectEnhancers("pipe", count);
    }
    pub fn useGlobalInterceptors(
        &self,
        interceptors: Vec<crate::interceptors::interceptors_consumer::NestInterceptor>,
    ) {
        let count = interceptors.len();
        self.getConfig()
            .useGlobalInterceptors(
                interceptors
                    .into_iter()
                    .map(|g| {
                        Arc::new(self.decorateDirect(g))
                            as crate::injector::instance_wrapper::Instance
                    })
                    .collect(),
            )
            .expect("typed enhancer registration");
        self.inspectDirectEnhancers("interceptor", count);
    }
    pub fn useGlobalFilters(
        &self,
        filters: Vec<
            crate::router::interfaces::exceptions_filter_interface::ExceptionFilterMetadata,
        >,
    ) {
        let values: Vec<crate::injector::instance_wrapper::Instance> = filters
            .into_iter()
            .map(|g| {
                Arc::new(self.decorateDirect(g)) as crate::injector::instance_wrapper::Instance
            })
            .collect();
        let config = self.getConfig();
        config
            .useGlobalFilters(values.clone())
            .expect("typed enhancer registration");
        let registered = config.getGlobalFilters();
        self.inspectDirectEnhancers(
            "filter",
            values
                .iter()
                .filter(|value| registered.iter().any(|v| Arc::ptr_eq(v, value)))
                .count(),
        );
    }
    pub fn useGlobalSelectedFilters(
        &self,
        filters: Vec<
            crate::router::interfaces::exceptions_filter_interface::SelectedExceptionFilter,
        >,
    ) {
        let count = filters.len();
        self.getConfig()
            .useGlobalFilters(
                filters
                    .into_iter()
                    .map(|filter| {
                        Arc::new(self.decorateDirect(filter))
                            as crate::injector::instance_wrapper::Instance
                    })
                    .collect(),
            )
            .expect("typed enhancer registration");
        self.inspectDirectEnhancers("filter", count);
    }
    /// Executes an already parsed request in-process. A network adapter will call this entry.
    pub async fn dispatch(&self, request: HttpRequest) -> Result<HttpResponse, String> {
        self.dispatchInner(request, None).await
    }
    /// Routes a platform body-parser failure through the registered middleware/error pipeline.
    pub async fn dispatchBodyError(
        &self,
        request: HttpRequest,
        error: HttpError,
    ) -> Result<HttpResponse, String> {
        self.dispatchInner(request, Some(error)).await
    }
    async fn dispatchInner(
        &self,
        request: HttpRequest,
        bodyError: Option<HttpError>,
    ) -> Result<HttpResponse, String> {
        let lifetime = request.lifetime();
        let response = self.dispatchRequest(request, bodyError).await?;
        self.adapter.retainRequestLifetime(&response, lifetime);
        Ok(response)
    }
    async fn dispatchRequest(
        &self,
        mut request: HttpRequest,
        bodyError: Option<HttpError>,
    ) -> Result<HttpResponse, String> {
        self.context.assertNotInPreviewMode("dispatch")?;
        self.init().await?;
        // HttpRequest::new is the convenience canonicalizing constructor.
        // A platform-supplied wire method must retain its exact case.
        request.normalizeHeaders();
        let head = request.method == "HEAD";
        let response = RouterExecutionContext::emptyResponse();
        let hooks = self.hooks.snapshot();
        let versioning = self.getConfig().getVersioning();
        if let Err(error) =
            crate::middleware::utils::prepareRequestedVersions(&mut request, versioning.as_ref())
        {
            return self
                .finishDispatchError(
                    HttpError::Unknown(error),
                    Arc::new(request),
                    &response,
                    head,
                    &hooks,
                )
                .await;
        }
        if let Some(error) = bodyError {
            let (boundary, snapshot) = {
                let state = self.routerState.lock().unwrap();
                (
                    state.parserBoundary.unwrap_or(0),
                    self.middleware.snapshot(),
                )
            };
            let request = Arc::new(request);
            // Same registration order as valid requests, but stop at the parser.
            // For example an earlier CORS preflight can end the response, while
            // a security hook registered before it will still apply its headers.
            let result = self
                .middleware
                .executeBeforeParser(snapshot, boundary, request.clone(), response.clone(), error)
                .await;
            return match result {
                Ok(()) if self.adapter.isHeadersSent(&response) => {
                    self.finishResponse(&request, &response, head, None, &hooks)
                }
                Ok(()) => {
                    self.finishDispatchError(
                        HttpError::Unknown(
                            "middleware completed without response or continuation".into(),
                        ),
                        request,
                        &response,
                        head,
                        &hooks,
                    )
                    .await
                }
                Err(error) => {
                    self.finishDispatchError(error, request, &response, head, &hooks)
                        .await
                }
            };
        }
        if let Some(hook) = &hooks.request {
            let result =
                crate::helpers::rethrow::invoke_callback(|| hook(&request, response.clone()))
                    .await
                    .map_err(HttpError::Unknown)
                    .and_then(|v| v);
            if let Err(error) = result {
                return self
                    .finishDispatchError(error, Arc::new(request), &response, head, &hooks)
                    .await;
            }
            if self.adapter.isHeadersSent(&response) {
                return self.finishResponse(&request, &response, head, None, &hooks);
            }
        }
        let (route_table, middleware_snapshot) = {
            let _state = self.routerState.lock().unwrap();
            (self.routes.getRoutes(), self.middleware.snapshot())
        };
        let selection =
            self.routes
                .resolveRouteFrom(&mut request, versioning.as_ref(), &route_table, 0);
        let request = Arc::new(request);
        // Route lookup is performed early for parameter-aware middleware,
        // but a lookup failure belongs at the router boundary. An earlier
        // application middleware (including security) may still respond.
        let (route, cursor, route_error) = match selection {
            Ok((route, cursor)) => (route, cursor, None),
            Err(error) => (None, 0, Some(error)),
        };
        let context = self.createRequestContext(&request)?;
        let error_context = context.clone();
        // Track the last request used by the router for the response hook.
        // Controller errors are caught at the route boundary, not by guessing
        // their origin after middleware has returned.
        let active = Arc::new(Mutex::new(request.clone()));
        let target: MiddlewareNext = {
            let req = request.clone();
            let res = response.clone();
            let route = route.clone();
            let routes = self.routes.clone();
            let route_hook = hooks.route.clone();
            let active = active.clone();
            let versioning = versioning.clone();
            Arc::new(move || {
                let route_error = route_error.clone();
                let mut req = req.clone();
                let res = res.clone();
                let mut route = route.clone();
                let routes = routes.clone();
                let context = context.clone();
                let route_hook = route_hook.clone();
                let active = active.clone();
                let route_table = route_table.clone();
                let versioning = versioning.clone();
                let mut cursor = cursor;
                Box::pin(async move {
                    if let Some(error) = route_error {
                        return Err(error);
                    }
                    loop {
                        // A Next callback never creates a second DI request scope.
                        let previous = std::mem::replace(&mut *active.lock().unwrap(), req.clone());
                        drop(previous);
                        let Some(selected) = route else {
                            return routes.invokeNotFound(req, res).await;
                        };
                        if let Some(hook) = &route_hook {
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                hook(&req.method, &selected.path)
                            }))
                            .map_err(|_| {
                                HttpError::Unknown("route trigger hook panicked".into())
                            })?;
                        }
                        let execution = crate::helpers::rethrow::invoke_callback(|| {
                            routes.executeWithContinuation(
                                selected.clone(),
                                req.clone(),
                                res.clone(),
                                context.clone(),
                            )
                        })
                        .await
                        .map_err(HttpError::Unknown)
                        .and_then(|result| result);
                        match execution {
                            Ok(false) => return Ok(()),
                            Ok(true) => {}
                            Err(error) => {
                                return routes
                                    .registerExceptionHandlerInContext(
                                        error,
                                        req,
                                        res,
                                        Some(&selected),
                                        Some(&context),
                                    )
                                    .await
                                    .map_err(HttpError::Unknown);
                            }
                        }
                        let mut continued = (*req).clone();
                        let (next, offset) = routes.resolveRouteFrom(
                            &mut continued,
                            versioning.as_ref(),
                            &route_table,
                            cursor,
                        )?;
                        cursor = offset;
                        route = next;
                        req = Arc::new(continued);
                    }
                })
            })
        };
        let middleware_result = self
            .middleware
            .executeSnapshot(
                middleware_snapshot,
                request.clone(),
                response.clone(),
                target,
                Some(&error_context),
                versioning.as_ref(),
            )
            .await;
        let middleware_result = middleware_result.and_then(|()| {
            if self.adapter.isHeadersSent(&response) {
                Ok(())
            } else {
                Err(HttpError::Unknown(
                    "middleware completed without response or continuation".into(),
                ))
            }
        });
        if let Err(error) = middleware_result {
            let active_request = active.lock().unwrap().clone();
            self.routes
                .registerExceptionHandlerInContext(
                    error,
                    active_request,
                    response.clone(),
                    None,
                    Some(&error_context),
                )
                .await?;
        }
        let active_request = active.lock().unwrap().clone();
        self.finishResponse(
            &active_request,
            &response,
            head,
            Some(&error_context),
            &hooks,
        )
    }
    fn createRequestContext(&self, request: &Arc<HttpRequest>) -> Result<crate::ContextId, String> {
        let context = ContextIdFactory::getByRequestDefault(Some(&RequestContext {
            value: request.clone(),
            context_id: None,
            nested_context_ids: HashMap::new(),
        }));
        self.context
            .registerRequestByContextId(request.clone(), &context)?;
        Ok(context)
    }
    async fn finishDispatchError(
        &self,
        error: HttpError,
        request: Arc<HttpRequest>,
        response: &ResponseRef,
        head: bool,
        hooks: &crate::adapters::http_hooks::HookSnapshot,
    ) -> Result<HttpResponse, String> {
        let context = self.createRequestContext(&request)?;
        self.routes
            .registerExceptionHandlerInContext(
                error,
                request.clone(),
                response.clone(),
                None,
                Some(&context),
            )
            .await?;
        self.finishResponse(&request, response, head, Some(&context), hooks)
    }
    fn finishResponse(
        &self,
        request: &HttpRequest,
        response: &ResponseRef,
        head: bool,
        context: Option<&crate::ContextId>,
        hooks: &crate::adapters::http_hooks::HookSnapshot,
    ) -> Result<HttpResponse, String> {
        let result = snapshot(response, head)?;
        if !result.sent {
            return Err("request completed without a response".into());
        }
        if let Some(context) = context {
            self.adapter.retainRequestContext(&result, context);
        }
        if let Some(hook) = &hooks.response
            && std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| hook(request, &result)))
                .is_err()
        {
            self.context
                .container()
                .logger()
                .log("Response prepared hook panicked");
        }
        Ok(result)
    }
}
fn snapshot(response: &ResponseRef, head: bool) -> Result<HttpResponse, String> {
    let mut result = response.lock().unwrap().clone();
    if head {
        let status = result.status.unwrap_or(200);
        if !(100..200).contains(&status)
            && !matches!(status, 204 | 205 | 304)
            && let Some(body) = result.body.as_ref()
        {
            use crate::adapters::HttpValue as V;
            let description = if let Some(value) = body.downcast_ref::<V>() {
                match value {
                    V::Null => Some((0, None)),
                    V::String(text) => Some((text.len(), Some("text/html; charset=utf-8"))),
                    V::Bytes(bytes) => Some((bytes.len(), Some("application/octet-stream"))),
                    value => Some((
                        serde_json::to_vec(&crate::helpers::json_value::to_json(value)?)
                            .map_err(|e| e.to_string())?
                            .len(),
                        Some("application/json; charset=utf-8"),
                    )),
                }
            } else if let Some(value) = body.downcast_ref::<serde_json::Value>() {
                Some((
                    serde_json::to_vec(value).map_err(|e| e.to_string())?.len(),
                    Some("application/json; charset=utf-8"),
                ))
            } else {
                None
            };
            if let Some((length, mime)) = description {
                if !result
                    .headers
                    .keys()
                    .any(|k| k.eq_ignore_ascii_case("content-length"))
                {
                    result
                        .headers
                        .insert("content-length".into(), vec![length.to_string()]);
                }
                if let Some(mime) = mime
                    && !result
                        .headers
                        .keys()
                        .any(|k| k.eq_ignore_ascii_case("content-type"))
                {
                    result
                        .headers
                        .insert("content-type".into(), vec![mime.into()]);
                }
            }
        }
        result.body = None;
    }
    Ok(result)
}
