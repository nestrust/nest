use crate::{
    adapters::{HttpRequest, HttpValue, MemoryHttpAdapter},
    router::{
        router_execution_context::RouterExecutionContext,
        router_response_controller::RouterResponseController,
        streaming_body::{
            BodySource, ChunkFuture, StreamingBody, WebResponse, isStreamingBodyConsumed,
            openStreamingBody,
        },
    },
    unit_tests::support::executor::block_on,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
struct Source {
    reads: Arc<AtomicUsize>,
    cancels: Arc<AtomicUsize>,
    fail_first: bool,
}
impl BodySource for Source {
    fn next(&mut self) -> ChunkFuture<'_> {
        Box::pin(async {
            let n = self.reads.fetch_add(1, Ordering::SeqCst);
            if self.fail_first || n == 1 {
                Err("failed source".into())
            } else {
                Ok(Some(HttpValue::from("one")))
            }
        })
    }
    fn cancel(&mut self) {
        self.cancels.fetch_add(1, Ordering::SeqCst);
    }
}
#[test]
fn streaming_one_consumer_and_cancellation_on_drop() {
    let reads = Arc::new(AtomicUsize::new(0));
    let cancels = Arc::new(AtomicUsize::new(0));
    let body = StreamingBody::new(Source {
        reads: reads.clone(),
        cancels: cancels.clone(),
        fail_first: false,
    });
    let mut it = openStreamingBody(&body).unwrap();
    assert!(isStreamingBodyConsumed(&body));
    assert!(openStreamingBody(&body).is_err());
    assert_eq!(block_on(it.next()).unwrap(), Some(HttpValue::from("one")));
    drop(it);
    assert_eq!(cancels.load(Ordering::SeqCst), 1);
}
#[test]
fn response_chunks_and_fetched_header_filter() {
    let controller = RouterResponseController::new(Arc::new(MemoryHttpAdapter));
    let res = RouterExecutionContext::emptyResponse();
    let web = WebResponse {
        status: 202,
        headers: std::collections::BTreeMap::from([
            ("connection".into(), vec!["keep-alive".into()]),
            ("content-encoding".into(), vec!["gzip".into()]),
            ("content-length".into(), vec!["200".into()]),
            ("set-cookie".into(), vec!["a=1".into(), "b=2".into()]),
        ]),
        body: Some(StreamingBody::fromValues(vec![
            HttpValue::from("hello"),
            HttpValue::Bytes(vec![33]),
            HttpValue::Number(42.0),
        ])),
        fetched: true,
    };
    block_on(controller.stream(
        Arc::new(web),
        &res,
        &HttpRequest::new("GET", "/"),
        Some(200),
    ))
    .unwrap();
    let r = res.lock().unwrap();
    assert_eq!(r.status, Some(202));
    assert!(!r.headers.contains_key("content-length"));
    assert!(!r.headers.contains_key("connection"));
    assert_eq!(r.headers["set-cookie"].len(), 2);
    assert_eq!(
        *r.body.clone().unwrap().downcast::<HttpValue>().unwrap(),
        HttpValue::Bytes(b"hello!42\n".to_vec())
    );
}
#[test]
fn first_chunk_error_before_headers_and_head_cancels_without_reading() {
    let controller = RouterResponseController::new(Arc::new(MemoryHttpAdapter));
    for (method, fail, expected_reads, expected_sent) in
        [("GET", true, 1, false), ("HEAD", false, 0, true)]
    {
        let reads = Arc::new(AtomicUsize::new(0));
        let cancels = Arc::new(AtomicUsize::new(0));
        let body = StreamingBody::new(Source {
            reads: reads.clone(),
            cancels: cancels.clone(),
            fail_first: fail,
        });
        let res = RouterExecutionContext::emptyResponse();
        let result = block_on(controller.stream(
            Arc::new(body),
            &res,
            &HttpRequest::new(method, "/"),
            Some(200),
        ));
        assert_eq!(result.is_ok(), !fail);
        assert_eq!(res.lock().unwrap().sent, expected_sent);
        assert_eq!(reads.load(Ordering::SeqCst), expected_reads);
        assert_eq!(cancels.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn request_disconnect_cancels_first_chunk_without_sending_headers() {
    struct WaitingBody {
        reads: Arc<AtomicUsize>,
        cancels: Arc<AtomicUsize>,
    }
    impl BodySource for WaitingBody {
        fn next(&mut self) -> ChunkFuture<'_> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            Box::pin(std::future::pending())
        }
        fn cancel(&mut self) {
            self.cancels.fetch_add(1, Ordering::SeqCst);
        }
    }

    let controller = RouterResponseController::new(Arc::new(MemoryHttpAdapter));
    for disconnect_before_read in [false, true] {
        let request = HttpRequest::new("GET", "/");
        let lifetime = request.lifetime();
        let response = RouterExecutionContext::emptyResponse();
        let reads = Arc::new(AtomicUsize::new(0));
        let cancels = Arc::new(AtomicUsize::new(0));
        let body = StreamingBody::new(WaitingBody {
            reads: reads.clone(),
            cancels: cancels.clone(),
        });
        let mut sending =
            std::pin::pin!(controller.stream(Arc::new(body), &response, &request, Some(200),));
        if !disconnect_before_read {
            crate::unit_tests::support::executor::assert_pending(sending.as_mut());
        }
        drop(lifetime);
        block_on(sending).unwrap();
        assert_eq!(
            reads.load(Ordering::SeqCst),
            usize::from(!disconnect_before_read)
        );
        assert_eq!(cancels.load(Ordering::SeqCst), 1);
        assert!(!response.lock().unwrap().sent);
    }
}

#[test]
fn destroy_unsent_body_cancels_native_stream() {
    use crate::{
        helpers::destroy_unsent_body::destroyUnsentBody,
        injector::instance_wrapper::Instance,
        router::streaming_body::{StreamingBody, isStreamingBodyConsumed},
    };
    let body = Arc::new(StreamingBody::fromValues(vec![
        crate::adapters::HttpValue::from("x"),
    ]));
    let value: Instance = body.clone();
    crate::unit_tests::support::executor::block_on(destroyUnsentBody(&value));
    assert!(isStreamingBodyConsumed(&body));
}

#[test]
fn stream_error_is_terminal_and_cancels_source_immediately() {
    let reads = Arc::new(AtomicUsize::new(0));
    let cancels = Arc::new(AtomicUsize::new(0));
    let body = StreamingBody::new(Source {
        reads: reads.clone(),
        cancels: cancels.clone(),
        fail_first: false,
    });
    let mut iterator = openStreamingBody(&body).unwrap();
    assert!(block_on(iterator.next()).unwrap().is_some());
    assert!(block_on(iterator.next()).is_err());
    assert_eq!(cancels.load(Ordering::SeqCst), 1);
    assert!(block_on(iterator.next()).unwrap().is_none());
    drop(iterator);
    assert_eq!(reads.load(Ordering::SeqCst), 2);
    assert_eq!(cancels.load(Ordering::SeqCst), 1);
}
#[test]
fn fetched_response_strips_connection_nominated_headers_and_merges_case_aliases() {
    use crate::router::streaming_body::getWebResponseHeaders;
    let mut response = WebResponse {
        status: 200,
        headers: std::collections::BTreeMap::from([
            ("Connection".into(), vec!["X-Hop, X-Secret".into()]),
            ("X-Hop".into(), vec!["hidden".into()]),
            ("x-secret".into(), vec!["hidden".into()]),
            ("X-Value".into(), vec!["a".into()]),
            ("x-value".into(), vec!["b".into()]),
        ]),
        body: None,
        fetched: true,
    };
    let headers = getWebResponseHeaders(&response);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers["x-value"], ["a", "b"]);
    response.fetched = false;
    assert!(getWebResponseHeaders(&response).contains_key("x-hop"));
}
