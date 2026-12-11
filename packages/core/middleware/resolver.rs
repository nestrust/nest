use super::{
    builder::{Middleware, MiddlewareConfiguration, MiddlewareEntry},
    utils::{isMiddlewareRouteExcludedWithVersion, matchesRequestedVersion},
};
use crate::{
    adapters::HttpRequest, application_config::VersioningOptions,
    injector::instance_wrapper::ContextId,
};
pub struct MiddlewareResolver;
impl MiddlewareResolver {
    pub fn resolveInstances(
        &self,
        config: &[MiddlewareConfiguration],
        request: &HttpRequest,
    ) -> Result<Vec<Middleware>, String> {
        self.resolveInstancesInContext(config, request, None, None)
    }
    pub fn resolveInstancesInContext(
        &self,
        config: &[MiddlewareConfiguration],
        request: &HttpRequest,
        context: Option<&ContextId>,
        versioning: Option<&VersioningOptions>,
    ) -> Result<Vec<Middleware>, String> {
        let mut result = vec![];
        for entry in config {
            if isMiddlewareRouteExcludedWithVersion(&entry.exclude, request, versioning) {
                continue;
            }
            let mut matched = false;
            for route in &entry.forRoutes {
                if route.matchesMount(request)?
                    && matchesRequestedVersion(
                        request,
                        versioning,
                        &route.routeInfo().version,
                        true,
                    )
                {
                    matched = true;
                    break;
                }
            }
            if matched {
                for middleware in &entry.middleware {
                    result.push(self.resolveMiddlewareInstance(middleware, context)?);
                }
            }
        }
        Ok(result)
    }
    fn resolveMiddlewareInstance(
        &self,
        middleware: &MiddlewareEntry,
        context: Option<&ContextId>,
    ) -> Result<Middleware, String> {
        match middleware {
            MiddlewareEntry::Callback(callback) => Ok(callback.clone()),
            MiddlewareEntry::Class(factory) => Ok(factory(
                context.ok_or("DI middleware requires request context")?,
            )),
        }
    }
}
