use super::{
    resolved_route_interface::ResolvedRoute,
    route_resolution_options_interface::RouteResolutionOptions,
};
use crate::{
    adapters::{HttpRequest, ResponseRef},
    exceptions::base_exception_filter::HttpError,
};
use std::{future::Future, pin::Pin, sync::Arc};
pub type ResolverFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;
/// The in-process registry is the native adapter's route table; socket adapters may implement this contract separately.
pub trait Resolver: Send + Sync {
    fn resolve(
        &self,
        routes: Vec<ResolvedRoute>,
        options: RouteResolutionOptions,
    ) -> Result<(), String>;
    fn registerResolvedRoute(&self, route: ResolvedRoute) -> Result<(), String>;
    fn registerNotFoundHandler(
        &self,
        request: Arc<HttpRequest>,
        response: ResponseRef,
    ) -> ResolverFuture<'_>;
    fn registerExceptionHandler(
        &self,
        error: HttpError,
        request: Arc<HttpRequest>,
        response: ResponseRef,
    ) -> ResolverFuture<'_>;
}
