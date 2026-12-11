use crate::injector::{
    abstract_instance_resolver::{AbstractInstanceResolver, InstanceResult},
    constants::STATIC_CONTEXT,
    container::NestContainer,
    instance_loader::InstanceLoader,
    instance_wrapper::{
        ContextId, DependencySpec, ForwardRef, InjectionToken, Instance, NativeConstructor,
        Provider, Scope,
    },
    module::{Module, ProviderRegistration},
};
use crate::interfaces::module_definition_interface::{
    ModuleDefinition, ModuleMetadata, NativeProvider,
};
use crate::scanner::DependenciesScanner;
use crate::unit_tests::support::executor::block_on;
use std::{
    future::{Future, poll_fn},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    task::{Context, Poll, Waker},
};
#[derive(Default)]
struct Root;
#[derive(Default)]
struct Child;
fn named(name: &str) -> InjectionToken {
    InjectionToken::named(name)
}
fn scan(metadata: ModuleMetadata) -> (Arc<NestContainer>, Arc<Module>, AbstractInstanceResolver) {
    let container = Arc::new(NestContainer::default());
    let root = block_on(
        DependenciesScanner::new(container.clone())
            .scan(&ModuleDefinition::static_module(metadata), &[]),
    )
    .unwrap();
    let resolver = AbstractInstanceResolver::new(container.clone());
    (container, root, resolver)
}
fn provider(name: &str, scope: Scope, ctor: NativeConstructor) -> NativeProvider {
    let mut registration = ProviderRegistration::custom(
        named(name),
        name,
        Provider::Factory {
            inject: ctor.dependencies.iter().map(|d| d.token.clone()).collect(),
        },
    );
    registration.scope = scope;
    NativeProvider::new(registration).with_constructor(ctor)
}
fn alias(name: &str, target: &str) -> NativeProvider {
    NativeProvider::new(ProviderRegistration::custom(
        named(name),
        name,
        Provider::Existing(named(target)),
    ))
}
fn number(value: Instance) -> usize {
    *value.downcast::<usize>().unwrap()
}
#[test]
fn find_strict_non_strict_each_and_current_registry_order() {
    let token = named("shared");
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.providers.push(NativeProvider::value(
        token.clone(),
        "shared root",
        Arc::new(1usize),
    ));
    let mut child = ModuleMetadata::new::<Child>("Child");
    child.providers.push(NativeProvider::value(
        token.clone(),
        "shared child",
        Arc::new(2usize),
    ));
    root.imports.push(ModuleDefinition::static_module(child));
    let (container, root, resolver) = scan(root);
    let child = root
        .imports()
        .into_iter()
        .find(|m| m.name() == "Child")
        .unwrap();
    assert_eq!(
        number(
            resolver
                .find(&token, Some(root.id()), false)
                .unwrap()
                .one()
                .unwrap()
        ),
        1
    );
    assert_eq!(
        number(
            resolver
                .find(&token, Some(child.id()), false)
                .unwrap()
                .one()
                .unwrap()
        ),
        2
    );
    assert_eq!(
        number(resolver.find(&token, None, false).unwrap().one().unwrap()),
        2
    );
    // InstanceLinksHost's upstream each=true deliberately returns all links,
    // even when moduleId is provided.
    for strict in [None, Some(root.id())] {
        let values = resolver.find(&token, strict, true).unwrap();
        assert!(matches!(&values, InstanceResult::Each(_)));
        assert_eq!(
            values.each().into_iter().map(number).collect::<Vec<_>>(),
            vec![1, 2]
        );
    }
    assert!(resolver.find(&named("missing"), None, false).is_err());
    assert!(
        resolver
            .find(&token, Some("missing module"), false)
            .is_err()
    );
    let resolved =
        block_on(resolver.resolvePerContext(&token, &root, &ContextId::new(), true, true)).unwrap();
    assert_eq!(
        resolved.each().into_iter().map(number).collect::<Vec<_>>(),
        vec![1, 2]
    );
    container.removeModules(&[child]);
    assert_eq!(
        number(resolver.find(&token, None, false).unwrap().one().unwrap()),
        1
    );
    container
        .addProvider(
            NativeProvider::value(token.clone(), "replacement", Arc::new(3usize)),
            &root.token(),
        )
        .unwrap();
    assert_eq!(
        number(resolver.find(&token, None, false).unwrap().one().unwrap()),
        3
    );
}
#[test]
fn find_static_provider_does_not_construct_and_resolve_caches_it() {
    let count = Arc::new(AtomicUsize::new(0));
    let mut metadata = ModuleMetadata::new::<Root>("Root");
    metadata.providers.push(provider(
        "single",
        Scope::DEFAULT,
        NativeConstructor::sync(vec![], {
            let count = count.clone();
            move |_| {
                count.fetch_add(1, Ordering::SeqCst);
                Ok(Arc::new(7usize))
            }
        }),
    ));
    let (_container, module, resolver) = scan(metadata);
    let token = named("single");
    assert!(resolver.find(&token, None, false).is_err());
    assert_eq!(count.load(Ordering::SeqCst), 0);
    let a = block_on(resolver.resolvePerContext(&token, &module, &ContextId::new(), true, false))
        .unwrap()
        .one()
        .unwrap();
    let b = resolver.find(&token, None, false).unwrap().one().unwrap();
    assert!(Arc::ptr_eq(&a, &b));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
#[test]
fn find_rejects_scoped_alias_and_nonstatic_dependency_tree() {
    let mut metadata = ModuleMetadata::new::<Root>("Root");
    metadata.providers = vec![
        provider(
            "request",
            Scope::REQUEST,
            NativeConstructor::sync(vec![], |_| Ok(Arc::new(1usize))),
        ),
        provider(
            "transient",
            Scope::TRANSIENT,
            NativeConstructor::sync(vec![], |_| Ok(Arc::new(2usize))),
        ),
        alias("alias-request", "request"),
        alias("alias-transient", "transient"),
        provider(
            "dependent",
            Scope::DEFAULT,
            NativeConstructor::sync(vec![DependencySpec::required(named("request"))], |args| {
                Ok(args[0].clone().unwrap())
            }),
        ),
    ];
    let (_container, module, resolver) = scan(metadata);
    for (name, scope) in [
        ("request", Scope::REQUEST),
        ("transient", Scope::TRANSIENT),
        ("alias-request", Scope::REQUEST),
        ("alias-transient", Scope::TRANSIENT),
        ("dependent", Scope::REQUEST),
    ] {
        assert_eq!(resolver.introspect(&named(name)).unwrap(), scope);
        assert_eq!(
            resolver.find(&named(name), None, false).err().unwrap(),
            crate::errors::exceptions::InvalidClassScopeException::new(Some(
                if name == "alias-request" {
                    "request"
                } else if name == "alias-transient" {
                    "transient"
                } else {
                    name
                }
            ))
            .to_string()
        );
    }
    let a = ContextId::new();
    let b = ContextId::new();
    for (alias_name, target) in [
        ("alias-request", "request"),
        ("alias-transient", "transient"),
    ] {
        let get = |name: &str, c: &ContextId| {
            block_on(resolver.resolvePerContext(&named(name), &module, c, true, false))
                .unwrap()
                .one()
                .unwrap()
        };
        let first = get(alias_name, &a);
        let direct = get(target, &a);
        let other = get(alias_name, &b);
        assert!(Arc::ptr_eq(&first, &direct));
        assert!(!Arc::ptr_eq(&first, &other));
    }
}
#[test]
fn resolve_each_preserves_order_and_reports_any_error() {
    let token = named("multi");
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.providers.push(provider(
        "multi",
        Scope::REQUEST,
        NativeConstructor::sync(vec![], |_| Ok(Arc::new(1usize))),
    ));
    let mut child = ModuleMetadata::new::<Child>("Child");
    child.providers.push(provider(
        "multi",
        Scope::REQUEST,
        NativeConstructor::sync(vec![], |_| Err("child failure".into())),
    ));
    root.imports.push(ModuleDefinition::static_module(child));
    let (_container, module, resolver) = scan(root);
    let context = ContextId::new();
    assert_eq!(
        block_on(resolver.resolvePerContext(&token, &module, &context, true, true))
            .err()
            .unwrap(),
        "child failure"
    );
    assert_eq!(
        number(
            block_on(resolver.resolvePerContext(&token, &module, &context, true, false))
                .unwrap()
                .one()
                .unwrap()
        ),
        1
    );
}
#[test]
fn find_rejects_deferred_root_until_exact_target_completes() {
    struct Owner(Arc<ForwardRef<usize>>);
    let ready = Arc::new(AtomicBool::new(false));
    let mut root = ModuleMetadata::new::<Root>("Root");
    let target = NativeProvider::new(ProviderRegistration::class::<usize>(
        "target",
        Scope::DEFAULT,
        None,
    ))
    .with_constructor(NativeConstructor {
        dependencies: vec![],
        properties: vec![],
        factory: Arc::new({
            let ready = ready.clone();
            move |_| {
                let ready = ready.clone();
                Box::pin(poll_fn(move |_| {
                    if ready.load(Ordering::Acquire) {
                        Poll::Ready(Ok(Arc::new(42usize) as Instance))
                    } else {
                        Poll::Pending
                    }
                }))
            }
        }),
    });
    let owner = NativeProvider::new(ProviderRegistration::class::<Owner>(
        "owner",
        Scope::DEFAULT,
        None,
    ))
    .with_constructor(NativeConstructor::sync(
        vec![DependencySpec::forwardRef::<usize>(InjectionToken::of::<
            usize,
        >())],
        |args| {
            Ok(Arc::new(Owner(
                args[0].clone().unwrap().downcast().unwrap(),
            )))
        },
    ));
    root.providers = vec![owner, target];
    let (_container, module, resolver) = scan(root);
    let token = InjectionToken::of::<Owner>();
    let mut future =
        Box::pin(resolver.resolvePerContext(&token, &module, &STATIC_CONTEXT, true, false));
    let mut cx = Context::from_waker(Waker::noop());
    assert!(future.as_mut().poll(&mut cx).is_pending());
    assert!(resolver.find(&token, None, false).is_err());
    ready.store(true, Ordering::Release);
    let result = match future.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(value)) => value.one().unwrap(),
        _ => panic!("resolution must finish"),
    };
    assert!(Arc::ptr_eq(
        &result,
        &resolver.find(&token, None, false).unwrap().one().unwrap()
    ));
    assert_eq!(*result.downcast::<Owner>().unwrap().0.get().unwrap(), 42);
}
#[test]
fn resolve_holds_alias_registration_until_canonical_target_is_ready() {
    let ready = Arc::new(AtomicBool::new(false));
    let mut root = ModuleMetadata::new::<Root>("Root");
    root.providers = vec![
        provider(
            "target",
            Scope::REQUEST,
            NativeConstructor {
                dependencies: vec![],
                properties: vec![],
                factory: Arc::new({
                    let ready = ready.clone();
                    move |_| {
                        let ready = ready.clone();
                        Box::pin(poll_fn(move |_| {
                            if ready.load(Ordering::Acquire) {
                                Poll::Ready(Ok(Arc::new(4usize) as Instance))
                            } else {
                                Poll::Pending
                            }
                        }))
                    }
                }),
            },
        ),
        alias("alias", "target"),
    ];
    let (container, module, resolver) = scan(root);
    let token = named("alias");
    let context = ContextId::new();
    let mut future = Box::pin(resolver.resolvePerContext(&token, &module, &context, true, false));
    let mut cx = Context::from_waker(Waker::noop());
    assert!(future.as_mut().poll(&mut cx).is_pending());
    let replacement = || NativeProvider::value(token.clone(), "replacement", Arc::new(9usize));
    assert!(
        container
            .addProvider(replacement(), &module.token())
            .is_err()
    );
    ready.store(true, Ordering::Release);
    let Poll::Ready(Ok(resolved)) = future.as_mut().poll(&mut cx) else {
        panic!("resolution must finish against the original alias");
    };
    assert_eq!(number(resolved.one().unwrap()), 4);
    container
        .addProvider(replacement(), &module.token())
        .unwrap();
    assert_eq!(
        number(resolver.find(&token, None, false).unwrap().one().unwrap()),
        9
    );
}
#[test]
fn find_all_link_collections_and_typed_symbol_tokens() {
    struct Controller;
    struct Injectable;
    let (container, module, resolver) = scan(ModuleMetadata::new::<Root>("Root"));
    let token = InjectionToken::Symbol(4030);
    container
        .addProvider(
            NativeProvider::value(token.clone(), "symbol", Arc::new(11usize)),
            &module.token(),
        )
        .unwrap();
    container
        .addInjectable(
            NativeProvider::new(ProviderRegistration::class::<Injectable>(
                "injectable",
                Scope::DEFAULT,
                None,
            ))
            .with_constructor(NativeConstructor::sync(vec![], |_| {
                Ok(Arc::new(Injectable))
            })),
            &module.token(),
            None,
        )
        .unwrap();
    container
        .addController(
            NativeProvider::new(ProviderRegistration::class::<Controller>(
                "controller",
                Scope::DEFAULT,
                None,
            ))
            .with_constructor(NativeConstructor::sync(vec![], |_| {
                Ok(Arc::new(Controller))
            })),
            &module.token(),
        )
        .unwrap();
    block_on(
        InstanceLoader::new(
            container.clone(),
            crate::injector::injector::Injector::new(container),
            2,
        )
        .createInstancesOfDependencies(None),
    )
    .unwrap();
    assert_eq!(
        number(resolver.find(&token, None, false).unwrap().one().unwrap()),
        11
    );
    assert!(
        resolver
            .find(&InjectionToken::of::<Injectable>(), None, false)
            .unwrap()
            .one()
            .unwrap()
            .is::<Injectable>()
    );
    assert!(
        resolver
            .find(&InjectionToken::of::<Controller>(), None, false)
            .unwrap()
            .one()
            .unwrap()
            .is::<Controller>()
    );
}
