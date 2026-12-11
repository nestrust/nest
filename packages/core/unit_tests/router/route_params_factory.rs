use crate::{
    adapters::{HttpRequest, HttpValue},
    pipes::params_token_factory::RouteParamtypes as P,
    router::{
        route_params_factory::{NextCallback, RouteParamsFactory},
        router_execution_context::RouterExecutionContext,
    },
};
use std::sync::Arc;
#[test]
fn body_properties_headers_cookies_and_raw() {
    let mut req = HttpRequest::new("post", "/");
    req.body = HttpValue::Bytes(vec![7, 8]);
    req.rawBody = vec![7, 8];
    req.setHeader("X-TEST", "value");
    req.setHeader("cookie", "a=1; a=2; b=hello%20world");
    let req = Arc::new(req);
    let res = RouterExecutionContext::emptyResponse();
    let next: NextCallback = Arc::new(|| {});
    let get = |kind, data| {
        (*RouteParamsFactory
            .exchangeKeyForValue(kind, data, &req, &res, &next)
            .unwrap()
            .downcast::<HttpValue>()
            .unwrap())
        .clone()
    };
    assert_eq!(get(P::Body, Some("parent")), HttpValue::Null);
    assert_eq!(get(P::Body, Some("1")), HttpValue::Number(8.0));
    assert_eq!(get(P::Headers, Some("X-Test")), HttpValue::from("value"));
    assert_eq!(get(P::Cookies, Some("a")), HttpValue::from("1"));
    assert_eq!(get(P::Cookies, Some("b")), HttpValue::from("hello world"));
    assert_eq!(get(P::RawBody, None), HttpValue::Bytes(vec![7, 8]));
}
