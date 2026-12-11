use crate::{
    NativeResultStream,
    adapters::{AbstractHttpAdapter, HttpRequest, MemoryHttpAdapter},
    router::{
        router_execution_context::RouterExecutionContext,
        router_response_controller::{CustomHeader, RedirectResponse, RouterResponseController},
    },
    unit_tests::support::executor::block_on,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
#[test]
fn redirect_status_and_headers() {
    let adapter = Arc::new(MemoryHttpAdapter);
    let c = RouterResponseController::new(adapter.clone());
    let res = RouterExecutionContext::emptyResponse();
    assert_eq!(c.getStatusByMethod("POST"), 201);
    assert_eq!(c.getStatusByMethod("GET"), 200);
    c.setHeaders(
        &res,
        &[CustomHeader {
            name: "X-Test".into(),
            value: Arc::new(|| "ok".into()),
        }],
    )
    .unwrap();
    block_on(c.redirect(
        Some(RedirectResponse {
            url: "/actual".into(),
            statusCode: Some(307),
        }),
        &res,
        RedirectResponse {
            url: "/default".into(),
            statusCode: None,
        },
    ))
    .unwrap();
    let r = res.lock().unwrap();
    assert_eq!(r.status, Some(307));
    assert_eq!(r.headers["location"], vec!["/actual"]);
    assert_eq!(r.headers["x-test"], vec!["ok"]);
    drop(r);
    let res = RouterExecutionContext::emptyResponse();
    assert!(adapter.setHeader(&res, "x-test", "bad\r\nheader").is_err());
}

#[test]
fn sse_does_not_subscribe_after_disconnect() {
    let controller = RouterResponseController::new(Arc::new(MemoryHttpAdapter));
    let response = RouterExecutionContext::emptyResponse();
    let request = HttpRequest::new("GET", "/events");
    drop(request.lifetime());

    let subscriptions = Arc::new(AtomicUsize::new(0));
    let count = subscriptions.clone();
    let stream = Arc::new(NativeResultStream::from_factory(move || {
        count.fetch_add(1, Ordering::Relaxed);
        futures_util::stream::empty()
    }));
    block_on(controller.sseValueWithLimitTyped(stream.clone(), &response, &request, None, None))
        .unwrap();
    assert_eq!(subscriptions.load(Ordering::Relaxed), 0);
    assert!(!MemoryHttpAdapter.isHeadersSent(&response));
    assert!(response.lock().unwrap().headers.is_empty());

    let request = HttpRequest::new("GET", "/events");
    let response = RouterExecutionContext::emptyResponse();
    block_on(controller.sseValueWithLimitTyped(stream, &response, &request, None, None)).unwrap();
    assert_eq!(subscriptions.load(Ordering::Relaxed), 1);
    assert!(MemoryHttpAdapter.isHeadersSent(&response));
}

#[test]
fn sse_disconnect_during_subscription_takes_precedence_over_stream_error() {
    let controller = RouterResponseController::new(Arc::new(MemoryHttpAdapter));
    let response = RouterExecutionContext::emptyResponse();
    let request = HttpRequest::new("GET", "/events");
    let lifetime = Mutex::new(Some(request.lifetime()));
    let stream = NativeResultStream::from_factory(move || {
        drop(lifetime.lock().unwrap().take());
        futures_util::stream::iter([Err("stream failed after disconnect".into())])
    });

    block_on(controller.sseValueWithLimitTyped(Arc::new(stream), &response, &request, None, None))
        .unwrap();
    assert!(request.cancellation().isCancelled());
    assert!(!MemoryHttpAdapter.isHeadersSent(&response));
    assert!(response.lock().unwrap().headers.is_empty());
}
