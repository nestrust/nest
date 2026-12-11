use crate::{
    ContextId,
    unit_tests::support::executor::block_on,
    unit_tests::support::repl::{Scoped, instance, server},
};
#[test]
fn resolve_request_scope_uses_supplied_context() {
    let mut s = server();
    s.context.registerContext("same", ContextId::new());
    let a = instance(block_on(s.execute("resolve(Scoped, 'same')")).unwrap());
    let b = instance(block_on(s.execute("resolve(Scoped, same)")).unwrap());
    assert!(std::sync::Arc::ptr_eq(&a, &b));
    let c = instance(block_on(s.execute("resolve Scoped")).unwrap());
    assert!(!std::sync::Arc::ptr_eq(&a, &c));
    assert_eq!(c.downcast::<Scoped>().unwrap().inspect(), 42);
    assert!(block_on(s.execute("resolve(Scoped, missing)")).is_err());
    s.reset();
    assert!(s.context.context("same").is_err());
    block_on(s.close()).unwrap();
}
