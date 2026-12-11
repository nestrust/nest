//! Test-only adapter that intentionally discards calls, like upstream's NoopHttpAdapter.
use crate::{
    adapters::{AbstractHttpAdapter, HttpRequest, ResponseRef, StreamFuture},
    injector::instance_wrapper::Instance,
    router::streaming_body::Readable,
};
#[derive(Default)]
pub struct NoopHttpAdapter;
impl AbstractHttpAdapter for NoopHttpAdapter {
    fn stream(&self, _response: ResponseRef, body: Readable, _status: Option<u16>) -> StreamFuture {
        drop(body);
        Box::pin(async { Ok(()) })
    }
    fn reply(
        &self,
        _response: &ResponseRef,
        _body: Option<Instance>,
        _status: Option<u16>,
    ) -> Result<(), String> {
        Ok(())
    }
    fn status(&self, _response: &ResponseRef, _status: u16) -> Result<(), String> {
        Ok(())
    }
    fn end(&self, _response: &ResponseRef) -> Result<(), String> {
        Ok(())
    }
    fn redirect(&self, _response: &ResponseRef, _status: u16, _url: &str) -> Result<(), String> {
        Ok(())
    }
    fn setHeader(&self, _response: &ResponseRef, _name: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }
    fn appendHeader(
        &self,
        _response: &ResponseRef,
        _name: &str,
        _value: &str,
    ) -> Result<(), String> {
        Ok(())
    }
    fn isHeadersSent(&self, _response: &ResponseRef) -> bool {
        false
    }
    fn getRequestMethod(&self, _request: &HttpRequest) -> String {
        String::new()
    }
    fn getRequestUrl(&self, _request: &HttpRequest) -> String {
        String::new()
    }
    fn getRequestHostname(&self, _request: &HttpRequest) -> Option<String> {
        None
    }
}
#[test]
fn noop_adapter_never_mutates_response() {
    use crate::{
        adapters::HttpResponse,
        exceptions::base_exception_filter::{BaseExceptionFilter, HttpError},
    };
    use std::sync::{Arc, Mutex};
    let response = Arc::new(Mutex::new(HttpResponse::default()));
    BaseExceptionFilter::new(Arc::new(NoopHttpAdapter))
        .catch(&HttpError::new(404, "Not found"), &response)
        .unwrap();
    let result = response.lock().unwrap();
    assert!(result.status.is_none());
    assert!(result.body.is_none());
    assert!(!result.sent);
}
