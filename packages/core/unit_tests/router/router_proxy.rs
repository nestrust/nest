use crate::{
    adapters::{HttpRequest, MemoryHttpAdapter, ResponseRef},
    exceptions::{base_exception_filter::HttpError, exceptions_handler::ExceptionsHandler},
    router::{
        interfaces::exceptions_filter_interface::ExceptionFilterMetadata,
        router_execution_context::RouterExecutionContext, router_proxy::RouterProxy,
    },
    unit_tests::support::executor::block_on,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

fn observed_handler(
    request: Arc<HttpRequest>,
    response: ResponseRef,
    expected_error: HttpError,
) -> (Arc<ExceptionsHandler>, Arc<AtomicUsize>) {
    let seen = Arc::new(AtomicUsize::new(0));
    let visits = seen.clone();
    let mut handler = ExceptionsHandler::new(Arc::new(MemoryHttpAdapter));
    handler.setCustomFilters(vec![ExceptionFilterMetadata {
        statuses: vec![],
        func: Arc::new(move |error, req, res| {
            assert_eq!(error, expected_error);
            assert!(Arc::ptr_eq(&req, &request));
            assert!(Arc::ptr_eq(&res, &response));
            visits.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Ok(false) })
        }),
    }]);
    (Arc::new(handler), seen)
}

#[test]
fn create_proxy_passes_immediate_and_deferred_errors_to_the_filter() {
    for deferred in [false, true] {
        let request = Arc::new(HttpRequest::new("GET", "/proxy"));
        let response = RouterExecutionContext::emptyResponse();
        let error = HttpError::new(409, "route failed").withCause("cause");
        let (handler, seen) = observed_handler(request.clone(), response.clone(), error.clone());
        let proxy = RouterProxy.createProxy(
            Arc::new(move |_, _| {
                let error = error.clone();
                Box::pin(async move {
                    if deferred {
                        tokio::task::yield_now().await;
                    }
                    Err(error)
                })
            }),
            handler,
        );
        assert_eq!(seen.load(Ordering::SeqCst), 0);
        block_on(proxy(request, response.clone())).unwrap();
        assert_eq!(seen.load(Ordering::SeqCst), 1);
        assert_eq!(response.lock().unwrap().status, Some(409));
    }
}

#[test]
fn exception_layer_proxy_passes_the_original_error_and_filters_the_replacement() {
    for deferred in [false, true] {
        let request = Arc::new(HttpRequest::new("POST", "/proxy"));
        let response = RouterExecutionContext::emptyResponse();
        let original = HttpError::new(400, "original");
        let expected_original = original.clone();
        let replacement = HttpError::new(422, "mapped error");
        let (handler, seen) =
            observed_handler(request.clone(), response.clone(), replacement.clone());
        let proxy = RouterProxy.createExceptionLayerProxy(
            Arc::new(move |error, _, _| {
                assert_eq!(error, expected_original);
                let replacement = replacement.clone();
                Box::pin(async move {
                    if deferred {
                        tokio::task::yield_now().await;
                    }
                    Err(replacement)
                })
            }),
            handler,
        );
        assert_eq!(seen.load(Ordering::SeqCst), 0);
        block_on(proxy(original, request, response.clone())).unwrap();
        assert_eq!(seen.load(Ordering::SeqCst), 1);
        assert_eq!(response.lock().unwrap().status, Some(422));
    }
}
