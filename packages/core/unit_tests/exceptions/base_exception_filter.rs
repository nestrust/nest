use crate::{
    adapters::{AbstractHttpAdapter, HttpValue, MemoryHttpAdapter},
    exceptions::base_exception_filter::{BaseExceptionFilter, HttpError},
    router::router_execution_context::RouterExecutionContext,
};
use std::sync::Arc;
#[test]
fn exception_body_and_unknown_error_redaction() {
    let a = Arc::new(MemoryHttpAdapter);
    let f = BaseExceptionFilter::new(a.clone());
    let res = RouterExecutionContext::emptyResponse();
    f.catch(&HttpError::Unknown("secret database path".into()), &res)
        .unwrap();
    let r = res.lock().unwrap();
    assert_eq!(r.status, Some(500));
    let value = r.body.clone().unwrap().downcast::<HttpValue>().unwrap();
    assert_eq!(
        value.property("message"),
        Some(HttpValue::from("Internal server error"))
    );
    drop(r);
    let res = RouterExecutionContext::emptyResponse();
    f.catch(
        &HttpError::Http {
            status: 403,
            message: "secret".into(),
            expose: false,
        },
        &res,
    )
    .unwrap();
    let r = res.lock().unwrap();
    assert_eq!(r.status, Some(403));
    assert_eq!(
        r.body
            .clone()
            .unwrap()
            .downcast::<HttpValue>()
            .unwrap()
            .property("message"),
        Some(HttpValue::from("Forbidden"))
    );
    drop(r);
    let res = RouterExecutionContext::emptyResponse();
    a.reply(&res, Some(Arc::new(7usize)), Some(200)).unwrap();
    f.catch(&HttpError::new(400, "bad"), &res).unwrap();
    assert_eq!(res.lock().unwrap().status, Some(200));
}
