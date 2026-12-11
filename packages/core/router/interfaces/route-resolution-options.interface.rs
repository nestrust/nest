use super::resolved_route_interface::ResolvedRoute;
use std::sync::Arc;
pub type RouteObserver = Arc<dyn Fn(&ResolvedRoute) + Send + Sync>;
#[derive(Clone, Default)]
pub struct RouteResolutionOptions {
    pub onRouteResolved: Option<RouteObserver>,
    pub deferRegistration: bool,
}
