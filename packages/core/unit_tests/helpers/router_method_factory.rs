use crate::helpers::router_method_factory::{REQUEST_METHOD_MAP, RouterMethodFactory};
#[test]
fn all_upstream_methods_and_adapter_fallback() {
    let factory = RouterMethodFactory;
    for (i, name) in REQUEST_METHOD_MAP.iter().enumerate() {
        assert_eq!(factory.get(|s| Some(s.to_owned()), i).unwrap(), *name);
    }
    assert_eq!(
        factory.get(|s| (s == "use").then_some("fallback"), 16),
        Some("fallback")
    );
    assert_eq!(
        factory.get(|s| (s == "use").then_some("fallback"), usize::MAX),
        Some("fallback")
    );
    assert_eq!(factory.get::<()>(|_| None, 0), None);
}
