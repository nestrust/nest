use crate::contracts::{http::ResponseRef, instance::Instance};
pub trait HttpServer: Send + Sync {
    fn reply(
        &self,
        response: &ResponseRef,
        body: Option<Instance>,
        status: Option<u16>,
    ) -> Result<(), String>;
    fn end(&self, response: &ResponseRef) -> Result<(), String>;
    fn isHeadersSent(&self, response: &ResponseRef) -> bool;
}

use crate::HttpError;
use crate::HttpRequest;
use std::{future::Future, pin::Pin, sync::Arc};
pub type RequestHook = Arc<
    dyn for<'a> Fn(
            &'a HttpRequest,
            ResponseRef,
        ) -> Pin<Box<dyn Future<Output = Result<(), HttpError>> + Send + 'a>>
        + Send
        + Sync,
>;

pub use RequestHook as SecurityRequestHook;
pub type RouteMatchingOptions = HttpRouteMatchingOptions;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HttpRouteMatchingOptions {
    pub caseSensitive: bool,
}
impl Default for HttpRouteMatchingOptions {
    fn default() -> Self {
        Self {
            caseSensitive: true,
        }
    }
}
/// Additional routing facts used by Core dispatch and security exclusions.
/// Kept separate from HttpRouteMatchingOptions to preserve existing struct literals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct HttpSecurityRouteMatchingOptions {
    pub ignoreTrailingSlash: bool,
    pub maxParamLength: Option<usize>,
}
