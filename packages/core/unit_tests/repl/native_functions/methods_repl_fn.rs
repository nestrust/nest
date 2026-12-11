use crate::{
    unit_tests::support::executor::block_on,
    unit_tests::support::repl::{server, text},
};
#[test]
fn methods_uses_macro_metadata_without_running_provider_methods() {
    let mut s = server();
    let output = text(block_on(s.execute("methods(Service)")).unwrap());
    assert!(output.contains("findAll"));
    assert!(output.contains("findOne"));
    assert!(!output.contains("private"));
    assert!(!output.contains("staticMethod"));
    let scoped = text(block_on(s.execute("methods(Scoped)")).unwrap());
    assert!(scoped.contains("inspect"));
    let ctrl = text(block_on(s.execute("methods(DemoController)")).unwrap());
    assert!(ctrl.contains("read"));
    assert!(block_on(s.execute("methods(SHARED)")).is_err());
    block_on(s.close()).unwrap();
}

#[test]
fn named_provider_methods_follow_current_explicit_metadata() {
    use crate::{
        injector::instance_wrapper::InjectionToken,
        services::reflector_service::{MetadataTarget, MetadataValue, Reflector},
    };
    let mut s = server();
    let reflector = s
        .context
        .app
        .get(&InjectionToken::of::<Reflector>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Reflector>()
        .unwrap();
    let target = MetadataTarget {
        token: InjectionToken::named("SHARED"),
        method: None,
    };
    let key = "nest:native:public-methods";
    reflector.set(
        key,
        target.clone(),
        MetadataValue::Array(vec![
            MetadataValue::String("findAll".into()),
            MetadataValue::String("findOne".into()),
        ]),
    );
    let out = text(block_on(s.execute("methods(SHARED)")).unwrap());
    assert_eq!(out, "\nMethods:\n ◻ findAll\n ◻ findOne\n\n");
    reflector.set(
        key,
        target.clone(),
        MetadataValue::Array(vec![MetadataValue::String("findOne".into())]),
    );
    assert_eq!(
        text(block_on(s.execute("methods(SHARED)")).unwrap()),
        "\nMethods:\n ◻ findOne\n\n"
    );
    reflector.set(key, target, MetadataValue::Array(vec![]));
    assert_eq!(
        text(block_on(s.execute("methods(SHARED)")).unwrap()),
        "\nMethods:\n\n"
    );
    block_on(s.close()).unwrap();
}

#[test]
fn methods_follow_runtime_class_for_named_and_substituted_tokens() {
    let mut s = server();
    for cmd in ["methods(NAMED_SERVICE)", "methods(AbstractService)"] {
        let out = text(block_on(s.execute(cmd)).unwrap());
        assert_eq!(out, "\nMethods:\n ◻ findAll\n ◻ findOne\n\n");
    }
    block_on(s.close()).unwrap();
}
