use crate::helpers::execution_context_host::{ContextArgument, ExecutionContextHost};
use std::{any::TypeId, sync::Arc};
fn args() -> Vec<ContextArgument> {
    vec![Arc::new("a"), Arc::new("b"), Arc::new("c")]
}
fn value(arg: Option<&ContextArgument>) -> Option<&&'static str> {
    arg.and_then(|a| a.downcast_ref::<&'static str>())
}
#[test]
fn basic_access() {
    let host = ExecutionContextHost::new(args(), Some(TypeId::of::<u8>()), Some("handler".into()));
    assert_eq!(host.getClass(), Some(TypeId::of::<u8>()));
    assert_eq!(host.getHandler(), Some("handler"));
    assert_eq!(host.getArgs().len(), 3);
    assert_eq!(value(host.getArgByIndex(0)), Some(&"a"));
    assert!(host.getArgByIndex(8).is_none());
}
#[test]
fn rpc_http_ws() {
    let host = ExecutionContextHost::new(args(), None, None);
    let rpc = host.switchToRpc();
    assert_eq!(value(rpc.getData()), Some(&"a"));
    assert_eq!(value(rpc.getContext()), Some(&"b"));
    let http = host.switchToHttp();
    assert_eq!(value(http.getRequest()), Some(&"a"));
    assert_eq!(value(http.getResponse()), Some(&"b"));
    assert_eq!(value(http.getNext()), Some(&"c"));
    let ws = host.switchToWs();
    assert_eq!(value(ws.getClient()), Some(&"a"));
    assert_eq!(value(ws.getData()), Some(&"b"));
    assert_eq!(value(ws.getPattern()), Some(&"c"));
}
#[test]
fn defaults_and_custom_type() {
    let mut h = ExecutionContextHost::new(vec![], None, None);
    assert_eq!(h.getType(), "http");
    h.setType("");
    assert_eq!(h.getType(), "http");
    h.setType("graphql");
    assert_eq!(h.getType(), "graphql");
    assert!(h.getClass().is_none());
    assert!(h.getHandler().is_none());
    assert!(h.switchToWs().getPattern().is_none());
}
