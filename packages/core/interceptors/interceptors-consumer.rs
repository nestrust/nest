use crate::{
    helpers::execution_context_host::{ContextArgument, ExecutionContextHost},
    injector::instance_wrapper::Instance,
};
pub use nest_common::contracts::interceptor::*;
use std::{any::TypeId, sync::Arc};
#[derive(Default)]
pub struct InterceptorsConsumer;
impl InterceptorsConsumer {
    pub async fn intercept(
        &self,
        interceptors: Vec<NestInterceptor>,
        args: Vec<ContextArgument>,
        instance: Option<TypeId>,
        callback: Option<String>,
        next: CallHandler,
        kind: Option<&str>,
    ) -> Result<Instance, String> {
        if interceptors.is_empty() {
            return Self::transformDeferred(next).await;
        }
        let mut context = self.createContext(args, instance, callback);
        if let Some(kind) = kind {
            context.setType(kind);
        }
        Self::createHandler(Arc::from(interceptors), context, 0, next)().await
    }
    fn createHandler(
        interceptors: Arc<[NestInterceptor]>,
        context: ExecutionContextHost,
        index: usize,
        next: CallHandler,
    ) -> CallHandler {
        Arc::new(move || {
            let (interceptors, context, next) =
                (interceptors.clone(), context.clone(), next.clone());
            Box::pin(async move {
                if let Some(interceptor) = interceptors.get(index) {
                    let inner =
                        Self::createHandler(interceptors.clone(), context.clone(), index + 1, next);
                    struct Lease(tokio::sync::watch::Sender<bool>);
                    impl Drop for Lease {
                        fn drop(&mut self) {
                            self.0.send_replace(true);
                        }
                    }
                    let (tx, rx) = tokio::sync::watch::channel(false);
                    let lease = Lease(tx);
                    let handler: CallHandler = Arc::new(move || {
                        let (mut expired, inner) = (rx.clone(), inner.clone());
                        Box::pin(async move {
                            let cancelled = async move {
                                while !*expired.borrow_and_update() {
                                    if expired.changed().await.is_err() {
                                        break;
                                    }
                                }
                            };
                            tokio::select! {
                                biased;
                                _ = cancelled => Err("interceptor continuation expired".into()),
                                result = async move { inner().await } => result,
                            }
                        })
                    });
                    let result = crate::helpers::rethrow::invoke_callback(|| {
                        interceptor(context.clone(), handler)
                    })
                    .await?;
                    let value = result?;
                    if let Some(stream) = value.downcast_ref::<NativeResultStream>() {
                        // An interceptor may defer calling handle() until its returned
                        // stream is polled. Keep the continuation valid for precisely
                        // that stream's lifetime, including cancellation and error.
                        return Ok(Arc::new(stream.with_lease(lease)?) as Instance);
                    }
                    drop(lease);
                    Ok(value)
                } else {
                    Self::transformDeferred(next).await
                }
            })
        })
    }
    pub fn createContext(
        &self,
        args: Vec<ContextArgument>,
        instance: Option<TypeId>,
        callback: Option<String>,
    ) -> ExecutionContextHost {
        ExecutionContextHost::new(args, instance, callback)
    }
    /// A Future resolves to either a single value or a NativeResultStream.
    /// Do not eagerly consume a stream: interceptors may map/recover it lazily.
    pub fn transformDeferred(next: CallHandler) -> InterceptorFuture {
        Box::pin(async move { crate::helpers::rethrow::invoke_callback(|| next()).await? })
    }
}
