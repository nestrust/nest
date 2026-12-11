use crate::{
    unit_tests::support::executor::block_on,
    unit_tests::support::repl::{Service, instance, server},
};
#[test]
fn get_and_alias_return_same_native_singleton() {
    let mut s = server();
    let a = instance(block_on(s.execute("get(Service)")).unwrap())
        .downcast::<Service>()
        .unwrap();
    let b = instance(block_on(s.execute("$('Service')")).unwrap())
        .downcast::<Service>()
        .unwrap();
    assert!(std::sync::Arc::ptr_eq(&a, &b));
    assert_eq!(a.findAll(), "items");
    assert_eq!(a.findOne(), "item");
    assert_eq!(Service::staticMethod(), "static");
    assert!(block_on(s.execute("get(Scoped)")).is_err());
    assert!(block_on(s.execute("get(unknown)")).is_err());
    block_on(s.close()).unwrap();
}
