use crate::router::{
    interfaces::exceptions_filter_interface::ExceptionFilterMetadata,
    route_conflict_detector::RoutePattern, router_execution_context::HandlerMetadata,
};
use std::sync::Arc;
/// Typed business-handler callback in the native route descriptor. The Core
/// dispatcher composes host/version filters, DI and the execution pipeline.
pub type ResolvedRouteHandler = crate::router::router_execution_context::HandlerCallback;
pub type HostCaptures = std::collections::BTreeMap<String, crate::adapters::HttpValue>;
type MatchHost = dyn Fn(&str) -> Result<Option<HostCaptures>, String> + Send + Sync;
/// Native equivalent of a RegExp host: a compiled matcher owned by the caller.
/// Supports positional/named capture keys and does not require Core to select a regex engine.
#[derive(Clone)]
pub struct HostMatcher(Arc<MatchHost>);
impl HostMatcher {
    pub fn new(
        matcher: impl Fn(&str) -> Result<Option<HostCaptures>, String> + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(matcher))
    }
    pub fn matches(&self, hostname: &str) -> Result<Option<HostCaptures>, String> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.0)(hostname)))
            .map_err(|_| "host matcher panicked".to_owned())?
    }
    pub(crate) fn sameMatcher(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
#[derive(Clone)]
pub struct ResolvedRoute {
    pub method: String,
    pub path: String,
    pub rawPath: Option<String>,
    pub host: Option<String>,
    pub version: Option<Vec<Option<String>>>,
    pub methodVersion: Option<Vec<Option<String>>>,
    pub controllerVersion: Option<Vec<Option<String>>>,
    /// Present for discovered controller routes; absent for manual routes.
    pub instanceWrapper: Option<Arc<crate::injector::instance_wrapper::InstanceWrapper>>,
    pub(crate) controllerModule: Option<crate::ModuleRef>,
    pub methodName: String,
    pub(crate) graphEntrypoint: Option<(
        String,
        crate::inspector::interfaces::entrypoint_interface::Entrypoint,
    )>,
    pub handler: Arc<HandlerMetadata>,
    pub filters: Vec<ExceptionFilterMetadata>,
    pub(crate) pattern: RoutePattern,
    pub(crate) hostPattern: Option<RoutePattern>,
    pub(crate) hostMatcher: Option<HostMatcher>,
}
impl ResolvedRoute {
    /// Adapter inspection may distinguish declared host patterns and typed
    /// predicates without depending on the internal compiled path grammar.
    pub fn getHostMatcher(&self) -> Option<&HostMatcher> {
        self.hostMatcher.as_ref()
    }
    pub fn targetCallback(&self) -> &ResolvedRouteHandler {
        &self.handler.handler
    }

    pub fn withHostMatcher(mut self, matcher: HostMatcher) -> Self {
        self.hostMatcher = Some(matcher);
        self.host = None;
        self.hostPattern = None;
        self
    }
    pub fn new(
        method: impl Into<String>,
        path: impl Into<String>,
        handler: HandlerMetadata,
    ) -> Result<Self, String> {
        crate::router::router_execution_context::RouterExecutionContext::validateMetadata(
            &handler,
        )?;
        let method = method.into().to_ascii_uppercase();
        super::super::router_explorer::validateMethod(&method)?;
        let path = path.into();
        let pattern = RoutePattern::compile(&path)?;
        let methodName = handler.methodName.clone();
        Ok(Self {
            method,
            rawPath: None,
            path,
            host: None,
            version: None,
            methodVersion: None,
            controllerVersion: None,
            instanceWrapper: None,
            controllerModule: None,
            methodName,
            graphEntrypoint: None,
            hostMatcher: handler.hostMatcher.clone(),
            handler: Arc::new(handler),
            filters: vec![],
            pattern,
            hostPattern: None,
        })
    }
}
