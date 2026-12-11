/// Native class enhancer contracts: futures own their inputs so request-scoped
/// instances can be held across await without holding registry locks.
pub trait CanActivate: Send + Sync + 'static {
    fn canActivate(
        self: std::sync::Arc<Self>,
        context: super::execution_context_host::ExecutionContextHost,
    ) -> super::guard::GuardFuture;
}
pub trait PipeTransformClass: Send + Sync + 'static {
    fn transform(
        self: std::sync::Arc<Self>,
        value: super::instance::Instance,
        metadata: super::pipe::PipeArgumentMetadata,
    ) -> super::pipe::PipeFuture;
}
pub trait InterceptorClass: Send + Sync + 'static {
    fn intercept(
        self: std::sync::Arc<Self>,
        context: super::execution_context_host::ExecutionContextHost,
        next: super::interceptor::CallHandler,
    ) -> super::interceptor::InterceptorFuture;
}
pub trait ExceptionFilterClass: Send + Sync + 'static {
    fn catch(
        self: std::sync::Arc<Self>,
        error: super::http_error::HttpError,
        request: std::sync::Arc<super::http::HttpRequest>,
        response: super::http::ResponseRef,
    ) -> super::exception_filter::FilterFuture;
    fn statuses() -> Vec<u16> {
        vec![]
    }
    fn exceptionTypes() -> Vec<std::any::TypeId> {
        vec![]
    }
}
