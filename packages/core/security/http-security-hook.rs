use super::{
    cross_origin_protection::CrossOriginProtection, security_headers::ResolvedSecurityHeaders,
};
use crate::{
    adapters::{AbstractHttpAdapter, HttpRequest, ResponseRef},
    exceptions::base_exception_filter::HttpError,
};
use std::sync::{Arc, RwLock};
#[derive(Clone, Default)]
struct Configuration {
    headers: Option<Arc<ResolvedSecurityHeaders>>,
    protection: Option<Arc<CrossOriginProtection>>,
    logicalExclusions: Option<Vec<crate::middleware::routes_mapper::RouteInfo>>,
}
#[derive(Default)]
pub struct HttpSecurityHook {
    state: RwLock<Configuration>,
}
impl HttpSecurityHook {
    pub fn setHeaders(&self, headers: ResolvedSecurityHeaders) {
        self.state.write().unwrap().headers = Some(Arc::new(headers));
    }
    pub fn setCrossOriginProtection(&self, protection: CrossOriginProtection) {
        let mut state = self.state.write().unwrap();
        state.logicalExclusions = None;
        let previous = state.protection.replace(Arc::new(protection));
        drop(state);
        drop(previous);
    }
    pub fn setLogicalCrossOriginProtection(
        &self,
        protection: CrossOriginProtection,
        routes: Vec<crate::middleware::routes_mapper::RouteInfo>,
    ) -> Result<(), String> {
        // Validate route syntax and exclusivity before publication.
        protection.clone().resolveExclusions(routes.clone())?;
        let mut state = self.state.write().unwrap();
        state.protection = Some(Arc::new(protection));
        state.logicalExclusions = Some(routes);
        Ok(())
    }
    /// Resolve logical route exclusions after global prefix/versioning have been configured.
    pub fn init(
        &self,
        config: Arc<crate::application_config::ApplicationConfig>,
    ) -> Result<(), String> {
        let mut state = self.state.write().unwrap();
        if let (Some(protection), Some(routes)) = (&state.protection, &state.logicalExclusions) {
            let extractor =
                crate::middleware::route_info_path_extractor::RouteInfoPathExtractor::new(config);
            let routes = routes
                .iter()
                .flat_map(|route| extractor.extractExclusionsFrom(route))
                .collect();
            state.protection = Some(Arc::new((**protection).clone().resolveExclusions(routes)?));
        }
        Ok(())
    }
    pub fn handle(
        &self,
        adapter: &dyn AbstractHttpAdapter,
        request: &HttpRequest,
        response: &ResponseRef,
    ) -> Result<Option<HttpError>, String> {
        self.handleWithVersioning(adapter, request, response, None)
    }
    pub fn handleWithVersioning(
        &self,
        adapter: &dyn AbstractHttpAdapter,
        request: &HttpRequest,
        response: &ResponseRef,
        versioning: Option<&crate::application_config::VersioningOptions>,
    ) -> Result<Option<HttpError>, String> {
        let state = self.state.read().unwrap().clone();
        if let Some(h) = state.headers {
            for (name, value) in &h.headers {
                adapter.setHeader(response, name, value)?;
            }
            for name in &h.removeHeaders {
                adapter.removeHeader(response, name)?;
            }
        }
        Ok(state
            .protection
            .and_then(|p| p.checkForAdapter(adapter, request, versioning)))
    }
}
