use super::{
    http::{HttpRequest, ResponseRef},
    http_error::HttpError,
};
use std::{future::Future, pin::Pin, sync::Arc};
pub type MiddlewareFuture = Pin<Box<dyn Future<Output = Result<(), HttpError>> + Send>>;
pub type MiddlewareNext = Arc<dyn Fn() -> MiddlewareFuture + Send + Sync>;
pub type Middleware =
    Arc<dyn Fn(Arc<HttpRequest>, ResponseRef, MiddlewareNext) -> MiddlewareFuture + Send + Sync>;
/// Use with #[Injectable] and register as a provider in the declaring module.
pub trait NestMiddleware: Send + Sync + 'static {
    fn r#use(
        self: Arc<Self>,
        request: Arc<HttpRequest>,
        response: ResponseRef,
        next: MiddlewareNext,
    ) -> MiddlewareFuture;
}
