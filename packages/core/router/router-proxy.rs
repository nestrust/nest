use crate::{
    adapters::{HttpRequest, ResponseRef},
    exceptions::{base_exception_filter::HttpError, exceptions_handler::ExceptionsHandler},
};
use std::{future::Future, pin::Pin, sync::Arc};
pub type RouterProxyFuture = Pin<Box<dyn Future<Output = Result<(), HttpError>> + Send>>;
pub type RouterProxyCallback =
    Arc<dyn Fn(Arc<HttpRequest>, ResponseRef) -> RouterProxyFuture + Send + Sync>;
pub type RouterExceptionCallback =
    Arc<dyn Fn(HttpError, Arc<HttpRequest>, ResponseRef) -> RouterProxyFuture + Send + Sync>;
pub type ProxiedCallback = Arc<
    dyn Fn(
            Arc<HttpRequest>,
            ResponseRef,
        ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>>
        + Send
        + Sync,
>;
pub type ProxiedExceptionCallback = Arc<
    dyn Fn(
            HttpError,
            Arc<HttpRequest>,
            ResponseRef,
        ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>>
        + Send
        + Sync,
>;
pub struct RouterProxy;
impl RouterProxy {
    pub fn createProxy(
        &self,
        target: RouterProxyCallback,
        handler: Arc<ExceptionsHandler>,
    ) -> ProxiedCallback {
        Arc::new(move |req, res| {
            let target = target.clone();
            let handler = handler.clone();
            Box::pin(async move {
                match crate::helpers::rethrow::invoke_callback(|| target(req.clone(), res.clone()))
                    .await
                {
                    Ok(Ok(())) => Ok(()),
                    Ok(Err(error)) => handler.next(error, req, res).await,
                    Err(error) => handler.next(HttpError::Unknown(error), req, res).await,
                }
            })
        })
    }
    pub fn createExceptionLayerProxy(
        &self,
        target: RouterExceptionCallback,
        handler: Arc<ExceptionsHandler>,
    ) -> ProxiedExceptionCallback {
        Arc::new(move |error, req, res| {
            let target = target.clone();
            let handler = handler.clone();
            Box::pin(async move {
                match crate::helpers::rethrow::invoke_callback(|| {
                    target(error, req.clone(), res.clone())
                })
                .await
                {
                    Ok(Ok(())) => Ok(()),
                    Ok(Err(error)) => handler.next(error, req, res).await,
                    Err(error) => handler.next(HttpError::Unknown(error), req, res).await,
                }
            })
        })
    }
}
