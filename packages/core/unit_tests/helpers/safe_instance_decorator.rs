use crate::helpers::safe_instance_decorator::makeSafeInstanceDecorator;
use std::sync::Arc;
#[test]
fn successful_decorator() {
    let d = makeSafeInstanceDecorator(|v: Arc<u32>| Ok(Arc::new(*v + 1)));
    assert_eq!(*d(Arc::new(5)), 6);
}
#[test]
fn fallback_on_failure() {
    let d = makeSafeInstanceDecorator(|_: Arc<u32>| Err("no".into()));
    let value = Arc::new(5);
    assert!(Arc::ptr_eq(&d(value.clone()), &value));
}
#[test]
fn fallback_on_panic() {
    let d = makeSafeInstanceDecorator(|_: Arc<u32>| panic!("no"));
    let value = Arc::new(5);
    assert!(Arc::ptr_eq(&d(value.clone()), &value));
}
