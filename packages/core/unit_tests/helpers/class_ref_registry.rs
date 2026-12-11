use crate::helpers::class_ref_registry::*;
use crate::injector::instance_wrapper::Instance;
use std::{any::TypeId, sync::Arc};
struct Wrapped;
struct Proxy;
struct Host;
struct Mixin;
struct Base;
#[test]
fn explicit_runtime_to_class_and_params_host_mapping() {
    let wrapped: Instance = Arc::new(Wrapped);
    let proxy: Instance = Arc::new(Proxy);
    assert_eq!(getClassRef(&wrapped), TypeId::of::<Wrapped>());
    registerClassRef(TypeId::of::<Proxy>(), TypeId::of::<Wrapped>());
    assert_eq!(getClassRef(&proxy), TypeId::of::<Wrapped>());
    let host = TypeId::of::<Host>();
    registerParamsHost(host, "mixedIn", TypeId::of::<Mixin>());
    assert_eq!(getParamsHost(host, "mixedIn"), TypeId::of::<Mixin>());
    assert_eq!(getParamsHost(host, "own"), host);
}
#[test]
fn parent_metadata_hierarchy_is_cycle_safe() {
    let host = TypeId::of::<Host>();
    let base = TypeId::of::<Base>();
    registerParent(host, base);
    registerParent(base, host);
    assert_eq!(classHierarchy(host), vec![host, base]);
    assert_eq!(classHierarchy(base), vec![base, host]);
}

#[test]
fn inherited_parameter_host_is_found_without_unbounded_parent_cycle() {
    use std::any::TypeId;
    struct A;
    struct B;
    struct C;
    struct H;
    let a = TypeId::of::<A>();
    let b = TypeId::of::<B>();
    let c = TypeId::of::<C>();
    let h = TypeId::of::<H>();
    crate::helpers::class_ref_registry::registerParent(a, b);
    crate::helpers::class_ref_registry::registerParent(b, c);
    crate::helpers::class_ref_registry::registerParent(c, a);
    crate::helpers::class_ref_registry::registerParamsHost(c, "run", h);
    assert_eq!(
        crate::helpers::class_ref_registry::getParamsHost(a, "run"),
        h
    );
    assert_eq!(
        crate::helpers::class_ref_registry::getParamsHost(a, "missing"),
        a
    );
    crate::helpers::class_ref_registry::registerParamsHost(b, "run", b);
    assert_eq!(
        crate::helpers::class_ref_registry::getParamsHost(a, "run"),
        b
    );
}
