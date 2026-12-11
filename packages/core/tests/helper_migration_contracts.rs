//! Source-only regression cases for previously partial upstream assertions.
use nest_core::helpers::{
    barrier::Barrier, router_method_factory::RouterMethodFactory,
    safe_instance_decorator::makeSafeInstanceDecorator,
};
use std::{
    future::Future,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Wake, Waker},
};

#[test]
fn barrier_releases_registered_waiters_exactly_at_target() {
    struct Count(AtomicUsize);
    impl Wake for Count {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let count = Arc::new(Count(AtomicUsize::new(0)));
    let waker = Waker::from(count.clone());
    let mut context = Context::from_waker(&waker);
    let barrier = Barrier::new(3);
    let mut a = Box::pin(barrier.signalAndWait());
    let mut b = Box::pin(barrier.signalAndWait());
    let mut observer = Box::pin(barrier.wait());
    assert!(a.as_mut().poll(&mut context).is_pending());
    assert!(b.as_mut().poll(&mut context).is_pending());
    assert!(observer.as_mut().poll(&mut context).is_pending());
    assert_eq!(count.0.load(Ordering::SeqCst), 0);
    barrier.signal();
    assert_eq!(count.0.load(Ordering::SeqCst), 3);
    assert!(a.as_mut().poll(&mut context).is_ready());
    assert!(b.as_mut().poll(&mut context).is_ready());
    assert!(observer.as_mut().poll(&mut context).is_ready());
    barrier.signal();
    assert_eq!(count.0.load(Ordering::SeqCst), 3);
}
#[test]
fn method_factory_matches_independent_upstream_enum() {
    // RequestMethod in upstream packages/common/enums/request-method.enum.ts.
    let expected = [
        (0, "get"),
        (1, "post"),
        (2, "put"),
        (3, "delete"),
        (4, "patch"),
        (5, "all"),
        (6, "options"),
        (7, "head"),
        (8, "search"),
        (9, "propfind"),
        (10, "proppatch"),
        (11, "mkcol"),
        (12, "copy"),
        (13, "move"),
        (14, "lock"),
        (15, "unlock"),
        (16, "query"),
    ];
    for (index, name) in expected {
        assert_eq!(
            RouterMethodFactory
                .get(|key| Some(key.to_owned()), index)
                .as_deref(),
            Some(name)
        );
    }
    assert_eq!(
        RouterMethodFactory
            .get(|key| Some(key.to_owned()), usize::MAX)
            .as_deref(),
        Some("use")
    );
}
#[test]
fn safe_decorator_preserves_input_identity_and_handles_hostile_accessor() {
    struct Hostile;
    impl Hostile {
        fn inspect(&self) {
            panic!("outside active context")
        }
    }
    let original = Arc::new(Hostile);
    let captured = original.clone();
    let replacement = Arc::new(Hostile);
    let expected = replacement.clone();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let decorate = makeSafeInstanceDecorator(move |value: Arc<Hostile>| {
        assert!(Arc::ptr_eq(&value, &captured));
        count.fetch_add(1, Ordering::SeqCst);
        Ok(replacement.clone())
    });
    assert!(Arc::ptr_eq(&decorate(original.clone()), &expected));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let hostile = makeSafeInstanceDecorator(|value: Arc<Hostile>| {
        value.inspect();
        Ok(value)
    });
    assert!(Arc::ptr_eq(&hostile(original.clone()), &original));
}
#[tokio::test]
async fn scanner_replaces_two_distinct_imports_preserving_original_tokens() {
    use nest_core::injector::{container::NestContainer, instance_wrapper::InjectionToken};
    use nest_core::interfaces::{
        module_definition_interface::{ModuleDefinition, ModuleMetadata},
        module_override_interface::ModuleOverride,
    };
    use nest_core::scanner::DependenciesScanner;
    #[derive(Default)]
    struct Root;
    #[derive(Default)]
    struct A;
    #[derive(Default)]
    struct B;
    #[derive(Default)]
    struct AReplacement;
    #[derive(Default)]
    struct BReplacement;
    let container = Arc::new(NestContainer::default());
    let a = ModuleDefinition::static_module(ModuleMetadata::new::<A>("A"));
    let b = ModuleDefinition::static_module(ModuleMetadata::new::<B>("B"));
    let a_key = container
        .getModuleCompiler()
        .compile(&a)
        .await
        .unwrap()
        .token;
    let b_key = container
        .getModuleCompiler()
        .compile(&b)
        .await
        .unwrap()
        .token;
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.imports = vec![a.clone(), b.clone()];
    let overrides = [
        ModuleOverride {
            moduleToReplace: a,
            newModule: ModuleDefinition::static_module(ModuleMetadata::new::<AReplacement>(
                "AReplacement",
            )),
        },
        ModuleOverride {
            moduleToReplace: b,
            newModule: ModuleDefinition::static_module(ModuleMetadata::new::<BReplacement>(
                "BReplacement",
            )),
        },
    ];
    let scanner = DependenciesScanner::new(container.clone());
    let modules = scanner
        .scanForModules(&ModuleDefinition::static_module(root), &overrides)
        .await
        .unwrap();
    scanner
        .scanModulesForDependencies(&modules, &overrides)
        .await
        .unwrap();
    assert_eq!(
        modules.iter().map(|m| m.name()).collect::<Vec<_>>(),
        ["Root", "AReplacement", "BReplacement"]
    );
    let a = container.getModuleByKey(&a_key).unwrap();
    let b = container.getModuleByKey(&b_key).unwrap();
    assert_eq!(a.metatype(), &InjectionToken::of::<AReplacement>());
    assert_eq!(b.metatype(), &InjectionToken::of::<BReplacement>());
    let imports = modules[0].imports();
    assert_eq!(imports.len(), 2);
    assert!(imports.iter().any(|m| Arc::ptr_eq(m, &a)));
    assert!(imports.iter().any(|m| Arc::ptr_eq(m, &b)));
}
#[test]
fn conflict_policy_keeps_independent_duplicate_and_shadow_levels() {
    use nest_core::application_config::{
        ApplicationConfig, RouteConflictPolicy, RouteConflictPolicyLevel,
    };
    let config = ApplicationConfig::default();
    let policy = RouteConflictPolicy::PerKind {
        duplicate: Some(RouteConflictPolicyLevel::Error),
        shadow: Some(RouteConflictPolicyLevel::Warn),
    };
    config.setRouteConflictPolicy(Some(policy));
    assert_eq!(config.getRouteConflictPolicy(), Some(policy));
}
