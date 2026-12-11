use crate::injector::instance_wrapper::{Instance, InstanceWrapper};
pub use nest_common::contracts::application_options::*;
use std::sync::{Arc, OnceLock, RwLock};
#[derive(Clone)]
pub struct ScopedApplicationEnhancer {
    pub kind: crate::constants::EnhancerSubtype,
    pub providerKey: crate::injector::instance_wrapper::InjectionToken,
    pub module: crate::injector::module_ref::ModuleRef,
}
impl ScopedApplicationEnhancer {
    pub async fn resolve(
        &self,
        context: &crate::injector::instance_wrapper::ContextId,
    ) -> Result<Instance, String> {
        self.module
            .resolve(&self.providerKey, Some(context.clone()), Default::default())
            .await?
            .one()
    }
    pub(crate) fn getInitialized(
        &self,
        context: &crate::injector::instance_wrapper::ContextId,
    ) -> Result<Option<Instance>, String> {
        self.module
            .getInitializedProvider(&self.providerKey, context)
    }
}
type VersioningSnapshot = (VersioningOptions, Option<Vec<Option<String>>>);

#[derive(Default)]
pub struct ApplicationConfig {
    pub(crate) httpServices: crate::adapters::http_services::HttpServices,
    pub(crate) tcpHandshake: OnceLock<crate::adapters::http_server::TcpHandshake>,
    scopedApplicationEnhancers: RwLock<Vec<ScopedApplicationEnhancer>>,
    globalPrefix: RwLock<(String, Arc<GlobalPrefixOptions>)>,
    ioAdapter: RwLock<Option<Instance>>,
    globalPipes: RwLock<Vec<Instance>>,
    globalFilters: RwLock<Vec<Instance>>,
    globalInterceptors: RwLock<Vec<Instance>>,
    globalGuards: RwLock<Vec<Instance>>,
    globalPreRequestHooks: RwLock<Vec<Instance>>,
    viewRenderer: RwLock<Option<crate::router::router_response_controller::ViewRenderer>>,
    // The native typed default is published with its strategy, so a neutral
    // version cannot be confused with missing configuration or an empty list.
    versioningOptions: RwLock<Option<VersioningSnapshot>>,
    routeConflictPolicy: RwLock<Option<RouteConflictPolicy>>,
    routeResolutionStrategy: RwLock<Option<RouteResolutionStrategy>>,
    cookieSigner: RwLock<Option<Arc<crate::helpers::cookies::cookie_signer::CookieSigner>>>,
    globalRequestPipes: RwLock<Vec<Arc<InstanceWrapper>>>,
    globalRequestFilters: RwLock<Vec<Arc<InstanceWrapper>>>,
    scopedFilterWarningEmitted: std::sync::atomic::AtomicBool,
    globalRequestInterceptors: RwLock<Vec<Arc<InstanceWrapper>>>,
    globalRequestGuards: RwLock<Vec<Arc<InstanceWrapper>>>,
}
impl ApplicationConfig {
    /// Set a platform-provided secure handshake before starting the native listener.
    pub fn setTcpHandshake(
        &self,
        handshake: crate::adapters::http_server::TcpHandshake,
    ) -> Result<(), String> {
        self.tcpHandshake
            .set(handshake)
            .map_err(|_| "TCP handshake has already been configured".into())
    }
    /// Mount a transport service at the HTTP wire boundary, for example a
    /// WebSocket upgrade or an Engine.IO polling endpoint.
    pub fn mountHttpService(
        &self,
        path: &str,
        service: crate::adapters::http_services::HttpService,
    ) -> Result<crate::adapters::http_services::HttpServiceMount, String> {
        self.httpServices.mount(path, service)
    }
    pub fn new(ioAdapter: Option<Instance>) -> Self {
        Self {
            ioAdapter: RwLock::new(ioAdapter),
            ..Self::default()
        }
    }
    pub fn setGlobalPrefix(&self, prefix: impl Into<String>) {
        self.globalPrefix.write().unwrap().0 = prefix.into();
    }
    pub fn getGlobalPrefix(&self) -> String {
        self.globalPrefix.read().unwrap().0.clone()
    }
    pub fn setGlobalPrefixOptions(&self, options: GlobalPrefixOptions) {
        self.globalPrefix.write().unwrap().1 = Arc::new(options);
    }
    pub fn getGlobalPrefixOptions(&self) -> GlobalPrefixOptions {
        self.global_prefix_options_snapshot().as_ref().clone()
    }
    pub(crate) fn global_prefix_options_snapshot(&self) -> Arc<GlobalPrefixOptions> {
        self.globalPrefix.read().unwrap().1.clone()
    }
    /// Set prefix and its exclusions in a single publication.
    pub fn set_global_prefix_config(
        &self,
        prefix: impl Into<String>,
        options: GlobalPrefixOptions,
    ) {
        *self.globalPrefix.write().unwrap() = (prefix.into(), Arc::new(options));
    }
    pub fn global_prefix_config(&self) -> (String, GlobalPrefixOptions) {
        let config = self.globalPrefix.read().unwrap();
        (config.0.clone(), config.1.as_ref().clone())
    }
    pub fn setIoAdapter(&self, adapter: Instance) {
        let previous = self.ioAdapter.write().unwrap().replace(adapter);
        drop(previous);
    }
    pub fn getIoAdapter(&self) -> Option<Instance> {
        self.ioAdapter.read().unwrap().clone()
    }
    pub fn setViewRenderer(
        &self,
        renderer: Option<crate::router::router_response_controller::ViewRenderer>,
    ) {
        let old = std::mem::replace(&mut *self.viewRenderer.write().unwrap(), renderer);
        drop(old);
    }
    pub fn getViewRenderer(
        &self,
    ) -> Option<crate::router::router_response_controller::ViewRenderer> {
        self.viewRenderer.read().unwrap().clone()
    }
    pub fn registerPreRequestHook(&self, hooks: Vec<Instance>) {
        self.globalPreRequestHooks.write().unwrap().extend(hooks);
    }
    pub fn getGlobalPreRequestHooks(&self) -> Vec<Instance> {
        self.globalPreRequestHooks.read().unwrap().clone()
    }
    pub fn enableVersioning(&self, options: VersioningOptions) {
        let defaults = (!options.defaultVersion.is_empty())
            .then(|| options.defaultVersion.iter().cloned().map(Some).collect());
        self.setVersioning(options, defaults);
    }
    /// Typed default versions: `None` within the list denotes VERSION_NEUTRAL.
    /// An empty list is an explicit empty version value; unlike the legacy API
    /// it does not mean that default metadata is absent.
    pub fn enableVersioningWithDefault(
        &self,
        options: VersioningOptions,
        defaults: Vec<Option<String>>,
    ) {
        self.setVersioning(options, Some(defaults));
    }
    fn setVersioning(
        &self,
        mut options: VersioningOptions,
        mut defaults: Option<Vec<Option<String>>>,
    ) {
        if let Some(defaults) = &mut defaults {
            let mut seen = std::collections::HashSet::new();
            defaults.retain(|version| seen.insert(version.clone()));
        }
        // Preserve the old public struct as the concrete-string projection.
        options.defaultVersion = defaults.iter().flatten().flatten().cloned().collect();
        let old = (*self.versioningOptions.write().unwrap()).replace((options, defaults));
        drop(old);
    }
    pub fn getVersioning(&self) -> Option<VersioningOptions> {
        self.versioningOptions
            .read()
            .unwrap()
            .as_ref()
            .map(|(options, _)| options.clone())
    }
    /// One coherent snapshot, retaining neutral and explicitly empty defaults.
    pub fn getVersioningWithDefault(
        &self,
    ) -> Option<(VersioningOptions, Option<Vec<Option<String>>>)> {
        self.versioningOptions.read().unwrap().clone()
    }
    pub fn setRouteConflictPolicy(&self, policy: Option<RouteConflictPolicy>) {
        *self.routeConflictPolicy.write().unwrap() = policy;
    }
    pub fn getRouteConflictPolicy(&self) -> Option<RouteConflictPolicy> {
        *self.routeConflictPolicy.read().unwrap()
    }
    pub fn setRouteResolutionStrategy(&self, strategy: Option<RouteResolutionStrategy>) {
        *self.routeResolutionStrategy.write().unwrap() = strategy;
    }
    pub fn getRouteResolutionStrategy(&self) -> Option<RouteResolutionStrategy> {
        *self.routeResolutionStrategy.read().unwrap()
    }
    pub fn setCookieSigner(
        &self,
        signer: Option<Arc<crate::helpers::cookies::cookie_signer::CookieSigner>>,
    ) {
        *self.cookieSigner.write().unwrap() = signer;
    }
    pub fn getCookieSigner(
        &self,
    ) -> Option<Arc<crate::helpers::cookies::cookie_signer::CookieSigner>> {
        self.cookieSigner.read().unwrap().clone()
    }

    pub fn addScopedApplicationEnhancers(&self, enhancers: Vec<ScopedApplicationEnhancer>) {
        self.scopedApplicationEnhancers
            .write()
            .unwrap()
            .extend(enhancers);
    }
    pub fn getScopedApplicationEnhancers(
        &self,
        kind: crate::constants::EnhancerSubtype,
    ) -> Vec<ScopedApplicationEnhancer> {
        self.scopedApplicationEnhancers
            .read()
            .unwrap()
            .iter()
            .filter(|e| e.kind == kind)
            .cloned()
            .collect()
    }
    pub fn addGlobalPipe(&self, value: Instance) {
        self.globalPipes.write().unwrap().push(value);
    }
    pub fn useGlobalPipes(
        &self,
        values: Vec<Instance>,
    ) -> Result<(), crate::errors::exceptions::InvalidEnhancerException> {
        for value in &values {
            crate::helpers::assert_enhancer::assertEnhancer(
                value,
                crate::helpers::assert_enhancer::EnhancerKind::Pipe,
                None,
            )?;
        }
        self.globalPipes.write().unwrap().extend(values);
        Ok(())
    }
    pub fn getGlobalPipes(&self) -> Vec<Instance> {
        self.globalPipes.read().unwrap().clone()
    }
    pub fn addGlobalRequestPipe(&self, value: Arc<InstanceWrapper>) {
        self.globalRequestPipes.write().unwrap().push(value);
    }
    pub fn getGlobalRequestPipes(&self) -> Vec<Arc<InstanceWrapper>> {
        self.globalRequestPipes.read().unwrap().clone()
    }

    pub fn addGlobalFilter(&self, value: Instance) {
        self.globalFilters.write().unwrap().push(value);
    }
    pub fn useGlobalFilters(
        &self,
        values: Vec<Instance>,
    ) -> Result<(), crate::errors::exceptions::InvalidEnhancerException> {
        self.use_global_filters_with_warning(values, |message| eprintln!("{message}"));
        Ok(())
    }
    /// Unlike JavaScript's permissive registry, invalid native filters cannot
    /// run and are skipped after emitting one diagnostic each.
    pub fn use_global_filters_with_warning(
        &self,
        mut values: Vec<Instance>,
        mut warn: impl FnMut(&str),
    ) {
        values.retain(|value| {
            crate::helpers::assert_enhancer::warnOnInvalidFilter(value, None, &mut warn)
        });
        self.globalFilters.write().unwrap().extend(values);
    }
    pub fn getGlobalFilters(&self) -> Vec<Instance> {
        self.globalFilters.read().unwrap().clone()
    }
    pub fn addGlobalRequestFilter(&self, value: Arc<InstanceWrapper>) {
        self.globalRequestFilters.write().unwrap().push(value);
    }
    pub fn getGlobalRequestFilters(&self) -> Vec<Arc<InstanceWrapper>> {
        self.globalRequestFilters.read().unwrap().clone()
    }
    pub(crate) fn takeScopedFilterWarning(&self) -> bool {
        use std::sync::atomic::Ordering;
        let has_scoped_filters = !self.globalRequestFilters.read().unwrap().is_empty()
            || !self
                .getScopedApplicationEnhancers(crate::constants::EnhancerSubtype::Filter)
                .is_empty();
        has_scoped_filters
            && !self
                .scopedFilterWarningEmitted
                .swap(true, Ordering::Relaxed)
    }

    pub fn addGlobalInterceptor(&self, value: Instance) {
        self.globalInterceptors.write().unwrap().push(value);
    }
    pub fn useGlobalInterceptors(
        &self,
        values: Vec<Instance>,
    ) -> Result<(), crate::errors::exceptions::InvalidEnhancerException> {
        for value in &values {
            crate::helpers::assert_enhancer::assertEnhancer(
                value,
                crate::helpers::assert_enhancer::EnhancerKind::Interceptor,
                None,
            )?;
        }
        self.globalInterceptors.write().unwrap().extend(values);
        Ok(())
    }
    pub fn getGlobalInterceptors(&self) -> Vec<Instance> {
        self.globalInterceptors.read().unwrap().clone()
    }
    pub fn addGlobalRequestInterceptor(&self, value: Arc<InstanceWrapper>) {
        self.globalRequestInterceptors.write().unwrap().push(value);
    }
    pub fn getGlobalRequestInterceptors(&self) -> Vec<Arc<InstanceWrapper>> {
        self.globalRequestInterceptors.read().unwrap().clone()
    }

    pub fn addGlobalGuard(&self, value: Instance) {
        self.globalGuards.write().unwrap().push(value);
    }
    pub fn useGlobalGuards(
        &self,
        values: Vec<Instance>,
    ) -> Result<(), crate::errors::exceptions::InvalidEnhancerException> {
        for value in &values {
            crate::helpers::assert_enhancer::assertEnhancer(
                value,
                crate::helpers::assert_enhancer::EnhancerKind::Guard,
                None,
            )?;
        }
        self.globalGuards.write().unwrap().extend(values);
        Ok(())
    }
    pub fn getGlobalGuards(&self) -> Vec<Instance> {
        self.globalGuards.read().unwrap().clone()
    }
    pub fn addGlobalRequestGuard(&self, value: Arc<InstanceWrapper>) {
        self.globalRequestGuards.write().unwrap().push(value);
    }
    pub fn getGlobalRequestGuards(&self) -> Vec<Arc<InstanceWrapper>> {
        self.globalRequestGuards.read().unwrap().clone()
    }
}
