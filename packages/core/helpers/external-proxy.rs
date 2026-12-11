use crate::{
    exceptions::{
        base_exception_filter::HttpError, external_exceptions_handler::ExternalExceptionsHandler,
    },
    helpers::execution_context_host::ExecutionContextHost,
    injector::instance_wrapper::Instance,
};
use std::{future::Future, pin::Pin, sync::Arc};
pub type ExternalFuture = Pin<Box<dyn Future<Output = Result<Instance, HttpError>> + Send>>;
pub type ExternalCallback = Arc<dyn Fn(Vec<Instance>) -> ExternalFuture + Send + Sync>;
pub struct ExternalErrorProxy;
impl ExternalErrorProxy {
    pub fn createProxy(
        &self,
        targetCallback: ExternalCallback,
        exceptionsHandler: Arc<ExternalExceptionsHandler>,
        kind: Option<String>,
    ) -> ExternalCallback {
        Arc::new(move |args| {
            let callback = targetCallback.clone();
            let handler = exceptionsHandler.clone();
            let kind = kind.clone();
            Box::pin(async move {
                let result = crate::helpers::rethrow::invoke_callback(|| callback(args.clone()))
                    .await
                    .unwrap_or_else(|e| Err(HttpError::Unknown(e)));
                match result {
                    Ok(result) => Ok(result),
                    Err(error) => {
                        let mut host = ExecutionContextHost::new(args, None, None);
                        if let Some(kind) = kind {
                            host.setType(&kind);
                        }
                        handler.next(error, host).await
                    }
                }
            })
        })
    }
}
