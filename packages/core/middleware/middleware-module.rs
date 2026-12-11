use super::{
    builder::{Middleware, MiddlewareFuture, MiddlewareNext},
    container::MiddlewareContainer,
    resolver::MiddlewareResolver,
};
use crate::{
    adapters::{HttpRequest, ResponseRef},
    exceptions::base_exception_filter::HttpError,
};
use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
};
pub(crate) struct MiddlewareSnapshot {
    global: Vec<Middleware>,
    configured: Vec<super::builder::MiddlewareConfiguration>,
}
#[derive(Default)]
pub struct MiddlewareModule {
    pub container: MiddlewareContainer,
    global: std::sync::RwLock<Vec<Middleware>>,
}
impl MiddlewareModule {
    pub fn new() -> Self {
        Self::default()
    }
    /// Unconditional application middleware runs before module-bound middleware.
    pub fn useMiddleware(&self, middleware: Vec<Middleware>) {
        self.global.write().unwrap().extend(middleware);
    }
    pub(crate) fn globalCount(&self) -> usize {
        self.global.read().unwrap().len()
    }
    /// Wire parsing has already produced an error, but middleware registered
    /// before the parser still runs in its original order. Never invoke module
    /// middleware or controllers on this path.
    pub(crate) async fn executeBeforeParser(
        &self,
        mut snapshot: MiddlewareSnapshot,
        count: usize,
        req: Arc<HttpRequest>,
        res: ResponseRef,
        error: HttpError,
    ) -> Result<(), HttpError> {
        snapshot.global.truncate(count);
        let terminal: MiddlewareNext = Arc::new(move || {
            let error = error.clone();
            Box::pin(async move { Err(error) })
        });
        let chain = Self::bindHandler(Arc::from(snapshot.global), 0, req, res, terminal);
        crate::helpers::rethrow::invoke_callback(|| chain())
            .await
            .map_err(HttpError::Unknown)?
    }
    /// Build complete generated configuration before publishing anything. Stable order:
    /// global modules first, then distance, then original module registration order.
    pub fn loadMiddlewareConfiguration(
        &self,
        container: &Arc<crate::injector::container::NestContainer>,
    ) -> Result<super::container::ModuleConfigurations, String> {
        self.loadMiddlewareConfigurationForRoutes(container, &[])
    }
    pub fn loadMiddlewareConfigurationForRoutes(
        &self,
        container: &Arc<crate::injector::container::NestContainer>,
        routes: &[crate::router::interfaces::resolved_route_interface::ResolvedRoute],
    ) -> Result<super::container::ModuleConfigurations, String> {
        self.loadMiddlewareConfigurationForMatching(
            container,
            routes,
            true,
            crate::adapters::HttpSecurityRouteMatchingOptions {
                ignoreTrailingSlash: true,
                maxParamLength: None,
            },
        )
    }
    pub(crate) fn loadMiddlewareConfigurationForMatching(
        &self,
        container: &Arc<crate::injector::container::NestContainer>,
        routes: &[crate::router::interfaces::resolved_route_interface::ResolvedRoute],
        caseSensitive: bool,
        pathOptions: crate::adapters::HttpSecurityRouteMatchingOptions,
    ) -> Result<super::container::ModuleConfigurations, String> {
        let _graph = container.tryGraphRead()?;
        if container.contextOptions().preview {
            return Ok(vec![]);
        }
        let mut modules = container.getModules().entries();
        modules.sort_by_key(|(_, module)| {
            (
                !module.isGlobal(),
                if module.isGlobal() {
                    0
                } else {
                    module.distance()
                },
            )
        });
        let mut result = Vec::new();
        for (key, module) in modules {
            if let Some(mut config) =
                self.loadConfiguration(container, &key, &module, routes, caseSensitive)?
            {
                for entry in &mut config {
                    entry.forRoutes = std::mem::take(&mut entry.forRoutes)
                        .into_iter()
                        .map(|r| r.withPathOptions(pathOptions))
                        .collect();
                    entry.exclude = std::mem::take(&mut entry.exclude)
                        .into_iter()
                        .map(|r| r.withPathOptions(pathOptions))
                        .collect();
                }
                result.push((key, config.into()));
            }
        }
        Ok(result)
    }
    fn loadConfiguration(
        &self,
        container: &Arc<crate::injector::container::NestContainer>,
        key: &str,
        module: &Arc<crate::injector::module::Module>,
        routes: &[crate::router::interfaces::resolved_route_interface::ResolvedRoute],
        caseSensitive: bool,
    ) -> Result<Option<Vec<super::builder::MiddlewareConfiguration>>, String> {
        let Some(metadata) = container.metadata(key) else {
            return Ok(None);
        };
        let Some(configure) = metadata.middlewareConfigurer else {
            return Ok(None);
        };
        let instance = module
            .instance()
            .map_err(|e| e.to_string())?
            .ok_or("middleware module instance not initialized")?;
        let mut builder = super::builder::MiddlewareBuilder::forApplicationWithRoutes(
            container.applicationConfig(),
            routes,
        )
        .withCaseSensitivity(caseSensitive);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            configure(
                instance,
                &mut builder,
                crate::injector::module_ref::ModuleRef::new(container, module),
            )
        }))
        .map_err(|_| format!("middleware configure callback panicked in module {key}"))??;
        Ok(Some(builder.build()))
    }
    pub fn registerMiddleware(
        &self,
        moduleKey: &str,
        config: Vec<super::builder::MiddlewareConfiguration>,
    ) {
        self.container.addConfig(config, moduleKey)
    }
    pub async fn registerRouteMiddleware(
        &self,
        req: Arc<HttpRequest>,
        res: ResponseRef,
        handler: MiddlewareNext,
    ) -> Result<(), HttpError> {
        self.registerRouteMiddlewareInContext(req, res, handler, None, None)
            .await
    }
    pub async fn registerRouteMiddlewareInContext(
        &self,
        req: Arc<HttpRequest>,
        res: ResponseRef,
        handler: MiddlewareNext,
        context: Option<&crate::ContextId>,
        versioning: Option<&crate::application_config::VersioningOptions>,
    ) -> Result<(), HttpError> {
        self.executeSnapshot(self.snapshot(), req, res, handler, context, versioning)
            .await
    }
    pub(crate) fn snapshot(&self) -> MiddlewareSnapshot {
        MiddlewareSnapshot {
            global: self.global.read().unwrap().clone(),
            configured: self.container.getConfigs(),
        }
    }
    pub(crate) async fn executeSnapshot(
        &self,
        snapshot: MiddlewareSnapshot,
        req: Arc<HttpRequest>,
        res: ResponseRef,
        handler: MiddlewareNext,
        context: Option<&crate::ContextId>,
        versioning: Option<&crate::application_config::VersioningOptions>,
    ) -> Result<(), HttpError> {
        let mut middleware = snapshot.global;
        let configured = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            MiddlewareResolver.resolveInstancesInContext(
                &snapshot.configured,
                &req,
                context,
                versioning,
            )
        }))
        .map_err(|_| HttpError::Unknown("middleware resolution panicked".into()))?
        .map_err(HttpError::Unknown)?;
        middleware.extend(configured);
        let chain = Self::bindHandler(Arc::from(middleware), 0, req, res, handler);
        crate::helpers::rethrow::invoke_callback(|| chain())
            .await
            .map_err(HttpError::Unknown)?
    }
    fn bindHandler(
        middleware: Arc<[Middleware]>,
        index: usize,
        req: Arc<HttpRequest>,
        res: ResponseRef,
        handler: MiddlewareNext,
    ) -> MiddlewareNext {
        Arc::new(move || -> MiddlewareFuture {
            if let Some(current) = middleware.get(index) {
                let next = Self::bindHandler(
                    middleware.clone(),
                    index + 1,
                    req.clone(),
                    res.clone(),
                    handler.clone(),
                );
                let current = current.clone();
                let (req, res) = (req.clone(), res.clone());
                Box::pin(async move {
                    // 0: active, 1: next entered, 2: middleware ended/cancelled.
                    struct NextLease(Arc<AtomicU8>, tokio::sync::watch::Sender<bool>);
                    impl Drop for NextLease {
                        fn drop(&mut self) {
                            self.0.store(2, Ordering::Release);
                            self.1.send_replace(true);
                        }
                    }
                    let state = Arc::new(AtomicU8::new(0));
                    let (tx, rx) = tokio::sync::watch::channel(false);
                    let _lease = NextLease(state.clone(), tx);
                    let response = res.clone();
                    let once: MiddlewareNext = Arc::new(move || {
                        let state = state.clone();
                        let mut expired = rx.clone();
                        let (next, response) = (next.clone(), response.clone());
                        Box::pin(async move {
                            match state.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
                            {
                                Ok(_) => {}
                                Err(1) => {
                                    return Err(HttpError::Unknown(
                                        "middleware next called twice".into(),
                                    ));
                                }
                                Err(_) => {
                                    return Err(HttpError::Unknown(
                                        "middleware next called after completion".into(),
                                    ));
                                }
                            }
                            if response.lock().unwrap().sent {
                                return Ok(());
                            }
                            let cancelled = async move {
                                while !*expired.borrow_and_update() {
                                    if expired.changed().await.is_err() {
                                        break;
                                    }
                                }
                            };
                            tokio::select! {
                                biased;
                                _ = cancelled => Err(HttpError::Unknown("middleware continuation expired".into())),
                                result = async move { next().await } => result,
                            }
                        })
                    });
                    crate::helpers::rethrow::invoke_callback(|| current(req, res, once))
                        .await
                        .map_err(HttpError::Unknown)?
                })
            } else {
                handler()
            }
        })
    }
}
