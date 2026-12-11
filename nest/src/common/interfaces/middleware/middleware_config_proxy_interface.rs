//! Port path for upstream `packages/common/interfaces/middleware/middleware-config-proxy.interface`.

use super::middleware_configuration_interface::MiddlewareRoute;

pub trait MiddlewareConfigProxy {
    fn exclude(&mut self, _routes: Vec<MiddlewareRoute>) {}
    fn for_routes(&mut self, _routes: Vec<MiddlewareRoute>) {}
}
