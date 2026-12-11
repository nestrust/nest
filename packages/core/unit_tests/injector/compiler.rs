use crate::{
    injector::{
        compiler::ModuleCompiler,
        opaque_key_factory::{
            by_reference_module_opaque_key_factory::ByReferenceModuleOpaqueKeyFactory,
            deep_hashed_module_opaque_key_factory::{DeepHashedModuleOpaqueKeyFactory, sha256},
        },
    },
    interfaces::module_definition_interface::{ForwardReference, ModuleDefinition, ModuleMetadata},
    unit_tests::support::executor::block_on,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
#[derive(Default)]
struct A;
#[test]
fn same_static_and_distinct_dynamic_reference() {
    let c = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let a = ModuleDefinition::static_module(ModuleMetadata::new::<A>("A"));
    let b = ModuleDefinition::static_module(ModuleMetadata::new::<A>("A"));
    assert_eq!(
        block_on(c.compile(&a)).unwrap().token,
        block_on(c.compile(&b)).unwrap().token
    );
    let a = ModuleDefinition::dynamic_module(ModuleMetadata::new::<A>("A"));
    let b = ModuleDefinition::dynamic_module(ModuleMetadata::new::<A>("A"));
    assert_eq!(
        block_on(c.compile(&a)).unwrap().token,
        block_on(c.compile(&a.clone())).unwrap().token
    );
    assert_ne!(
        block_on(c.compile(&a)).unwrap().token,
        block_on(c.compile(&b)).unwrap().token
    );
}
#[test]
fn deep_hash_and_forward_ref_cache() {
    let c = ModuleCompiler::new(Arc::new(DeepHashedModuleOpaqueKeyFactory::new()));
    let mut a = ModuleMetadata::new::<A>("A");
    a.dynamicFingerprint = Some("data".into());
    let x = ModuleDefinition::dynamic_module(a.clone());
    let y = ModuleDefinition::dynamic_module(a);
    assert_eq!(
        block_on(c.compile(&x)).unwrap().token,
        block_on(c.compile(&y)).unwrap().token
    );
    let count = Arc::new(AtomicUsize::new(0));
    let n = count.clone();
    let f = ModuleDefinition::Forward(ForwardReference::new(move || {
        n.fetch_add(1, Ordering::SeqCst);
        Ok(x.clone())
    }));
    let a = block_on(c.compile(&f)).unwrap().token;
    let b = block_on(c.compile(&f)).unwrap().token;
    assert_eq!(a, b);
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
#[test]
fn sha256_standard_vectors() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn extracts_static_and_dynamic_metadata_with_identity() {
    let compiler = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let static_def = ModuleDefinition::static_module(ModuleMetadata::new::<A>("A"));
    let dynamic_def = ModuleDefinition::dynamic_module(ModuleMetadata::new::<A>("A"));
    for (definition, expected_dynamic) in [(&static_def, false), (&dynamic_def, true)] {
        let (metadata, dynamic) = compiler.extractMetadata(definition).unwrap();
        assert_eq!(dynamic, expected_dynamic);
        assert_eq!(
            metadata.module.registration.token,
            crate::injector::instance_wrapper::InjectionToken::of::<A>()
        );
        assert_eq!(compiler.isDynamicModule(definition), expected_dynamic);
        let compiled = block_on(compiler.compile(definition)).unwrap();
        assert!(Arc::ptr_eq(&compiled.metadata, &metadata));
        assert_eq!(compiled.dynamicMetadata.is_some(), expected_dynamic);
        if let Some(dynamic) = compiled.dynamicMetadata {
            assert!(Arc::ptr_eq(&metadata, &dynamic));
        }
    }
}

#[test]
fn forward_reference_reuses_resolved_metadata_and_target_token() {
    let compiler = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let target = ModuleDefinition::dynamic_module(ModuleMetadata::new::<A>("A"));
    let calls = Arc::new(AtomicUsize::new(0));
    let reference = ForwardReference::new({
        let calls = calls.clone();
        let target = target.clone();
        move || {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(target.clone())
        }
    });
    let first = compiler.resolveForwardReference(&reference).unwrap();
    let second = compiler.resolveForwardReference(&reference).unwrap();
    let (ModuleDefinition::Dynamic(a), ModuleDefinition::Dynamic(b)) = (first, second) else {
        panic!("dynamic target expected")
    };
    assert!(Arc::ptr_eq(&a, &b));
    let def = ModuleDefinition::Forward(reference);
    let (metadata, dynamic) = compiler.extractMetadata(&def).unwrap();
    assert!(dynamic && Arc::ptr_eq(&a, &metadata));
    assert_eq!(
        block_on(compiler.compile(&target)).unwrap().token,
        block_on(compiler.compile(&def)).unwrap().token
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let static_target = ModuleDefinition::static_module(ModuleMetadata::new::<A>("A"));
    let static_ref = ModuleDefinition::Forward(ForwardReference::new({
        let target = static_target.clone();
        move || Ok(target.clone())
    }));
    assert_eq!(
        block_on(compiler.compile(&static_target)).unwrap().token,
        block_on(compiler.compile(&static_ref)).unwrap().token
    );
}

#[test]
fn forward_reference_failure_is_retryable() {
    let compiler = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let target = ModuleDefinition::static_module(ModuleMetadata::new::<A>("A"));
    let reference = ForwardReference::new({
        let ready = ready.clone();
        let target = target.clone();
        move || {
            if ready.load(Ordering::Acquire) {
                Ok(target.clone())
            } else {
                Err("not ready".into())
            }
        }
    });
    assert_eq!(
        compiler
            .resolveForwardReference(&reference)
            .err()
            .as_deref(),
        Some("not ready")
    );
    ready.store(true, Ordering::Release);
    let resolved = compiler.resolveForwardReference(&reference).unwrap();
    assert_eq!(
        block_on(compiler.compile(&resolved)).unwrap().token,
        block_on(compiler.compile(&target)).unwrap().token
    );
}

#[test]
fn forward_reference_is_compiler_local() {
    let a = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let b = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let calls = Arc::new(AtomicUsize::new(0));
    let r = ForwardReference::new({
        let calls = calls.clone();
        move || {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(ModuleDefinition::dynamic_module(ModuleMetadata::new::<A>(
                "A",
            )))
        }
    });
    let (ModuleDefinition::Dynamic(first), ModuleDefinition::Dynamic(second)) = (
        a.resolveForwardReference(&r).unwrap(),
        b.resolveForwardReference(&r).unwrap(),
    ) else {
        panic!("dynamic targets expected")
    };
    assert!(!Arc::ptr_eq(&first, &second));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(
        matches!(a.resolveForwardReference(&r).unwrap(), ModuleDefinition::Dynamic(m) if Arc::ptr_eq(&m, &first))
    );
}

#[test]
fn concurrent_forward_resolution_publishes_one_target() {
    let compiler = Arc::new(ModuleCompiler::new(Arc::new(
        ByReferenceModuleOpaqueKeyFactory::default(),
    )));
    let calls = Arc::new(AtomicUsize::new(0));
    let r = ForwardReference::new({
        let calls = calls.clone();
        move || {
            calls.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(10));
            Ok(ModuleDefinition::dynamic_module(ModuleMetadata::new::<A>(
                "A",
            )))
        }
    });
    let barrier = Arc::new(std::sync::Barrier::new(8));
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let c = compiler.clone();
            let r = r.clone();
            let b = barrier.clone();
            std::thread::spawn(move || {
                b.wait();
                block_on(c.compile(&ModuleDefinition::Forward(r))).unwrap()
            })
        })
        .collect();
    let outputs: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    for other in &outputs[1..] {
        assert_eq!(outputs[0].token, other.token);
        assert!(Arc::ptr_eq(&outputs[0].metadata, &other.metadata));
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn forward_resolver_panic_resets_cache() {
    let c = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let calls = AtomicUsize::new(0);
    let r = ForwardReference::new(move || {
        assert_ne!(
            calls.fetch_add(1, Ordering::SeqCst),
            0,
            "application callback panicked"
        );
        Ok(ModuleDefinition::static_module(ModuleMetadata::new::<A>(
            "A",
        )))
    });
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            || c.resolveForwardReference(&r)
        ))
        .is_err()
    );
    assert!(c.resolveForwardReference(&r).is_ok());
}

#[test]
fn reentrant_forward_resolver_returns_error_instead_of_deadlocking() {
    let c = Arc::new(ModuleCompiler::new(Arc::new(
        ByReferenceModuleOpaqueKeyFactory::default(),
    )));
    let holder = Arc::new(std::sync::OnceLock::<ForwardReference>::new());
    let r = ForwardReference::new({
        let c = Arc::downgrade(&c);
        let holder = Arc::downgrade(&holder);
        move || {
            c.upgrade()
                .unwrap()
                .resolveForwardReference(holder.upgrade().unwrap().get().unwrap())
        }
    });
    assert!(holder.set(r.clone()).is_ok());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = c.resolveForwardReference(&r);
        drop(holder);
        tx.send(result.err()).unwrap();
    });
    assert_eq!(
        rx.recv_timeout(std::time::Duration::from_secs(3))
            .unwrap()
            .as_deref(),
        Some("circular forward reference resolution")
    );
}

#[test]
fn forward_resolution_detects_two_thread_wait_cycle() {
    use std::sync::{Barrier, OnceLock, mpsc};
    let c = Arc::new(ModuleCompiler::new(Arc::new(
        ByReferenceModuleOpaqueKeyFactory::default(),
    )));
    let holders = Arc::new([OnceLock::<ForwardReference>::new(), OnceLock::new()]);
    let barrier = Arc::new(Barrier::new(2));
    for i in 0..2 {
        let c = Arc::downgrade(&c);
        let h = Arc::downgrade(&holders);
        let b = barrier.clone();
        let attempts = AtomicUsize::new(0);
        let r = ForwardReference::new(move || {
            if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                b.wait();
            }
            c.upgrade()
                .unwrap()
                .resolveForwardReference(h.upgrade().unwrap()[1 - i].get().unwrap())
        });
        assert!(holders[i].set(r).is_ok());
    }
    let (tx, rx) = mpsc::channel();
    for i in 0..2 {
        let c = c.clone();
        let h = holders.clone();
        let tx = tx.clone();
        std::thread::spawn(move || {
            tx.send(c.resolveForwardReference(h[i].get().unwrap()).err())
                .unwrap();
        });
    }
    for _ in 0..2 {
        assert_eq!(
            rx.recv_timeout(std::time::Duration::from_secs(3))
                .unwrap()
                .as_deref(),
            Some("circular forward reference resolution")
        );
    }
}

#[test]
fn unresolved_optional_reference_is_not_cached() {
    use std::sync::atomic::AtomicBool;
    let c = ModuleCompiler::new(Arc::new(ByReferenceModuleOpaqueKeyFactory::default()));
    let ready = Arc::new(AtomicBool::new(false));
    let calls = Arc::new(AtomicUsize::new(0));
    let target = ModuleDefinition::static_module(ModuleMetadata::new::<A>("A"));
    let reference = ForwardReference::optional({
        let ready = ready.clone();
        let calls = calls.clone();
        let target = target.clone();
        move || {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(ready.load(Ordering::Acquire).then(|| target.clone()))
        }
    });
    assert!(
        c.try_resolve_forward_reference(&reference)
            .unwrap()
            .is_none()
    );
    assert!(
        c.try_resolve_forward_reference(&reference)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        c.resolveForwardReference(&reference).err().as_deref(),
        Some("forward reference is not resolved yet")
    );
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    ready.store(true, Ordering::Release);
    let resolved = c
        .try_resolve_forward_reference(&reference)
        .unwrap()
        .unwrap();
    assert_eq!(
        block_on(c.compile(&resolved)).unwrap().token,
        block_on(c.compile(&target)).unwrap().token
    );
    assert!(
        c.try_resolve_forward_reference(&reference)
            .unwrap()
            .is_some()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    // The native reference's own cache is separate, also preserving absence.
    assert!(reference.try_resolve().unwrap().is_some());
    assert_eq!(calls.load(Ordering::SeqCst), 5);
    assert!(reference.try_resolve().unwrap().is_some());
    assert_eq!(calls.load(Ordering::SeqCst), 5);
}

#[test]
fn compile_async_awaits_dynamic_module_and_propagates_error() {
    use std::{future::poll_fn, task::Poll};
    let factory = Arc::new(ByReferenceModuleOpaqueKeyFactory::default());
    let c = ModuleCompiler::new(factory.clone());
    let expected: Arc<dyn crate::injector::opaque_key_factory::interfaces::module_opaque_key_factory_interface::ModuleOpaqueKeyFactory> = factory;
    assert!(Arc::ptr_eq(&c.moduleOpaqueKeyFactory(), &expected));
    let definition = ModuleDefinition::dynamic_module(ModuleMetadata::new::<A>("A"));
    let direct = block_on(c.compile(&definition)).unwrap();
    let mut polls = 0;
    let compiled = block_on(c.compile_async(poll_fn(|cx| {
        polls += 1;
        if polls == 1 {
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(Ok(definition.clone()))
        }
    })))
    .unwrap();
    assert_eq!(polls, 2);
    assert_eq!(compiled.token, direct.token);
    assert!(Arc::ptr_eq(&compiled.metadata, &direct.metadata));
    assert!(compiled.dynamicMetadata.is_some());
    assert_eq!(
        block_on(c.compile_async(async { Err("module factory failed".into()) }))
            .err()
            .as_deref(),
        Some("module factory failed")
    );
}

#[test]
fn stale_forward_cache_drops_application_values_outside_lock() {
    use crate::injector::instance_wrapper::InjectionToken;
    use crate::interfaces::NativeProvider;
    use std::sync::{Weak, atomic::AtomicBool, mpsc};
    use std::time::Duration;
    struct Reenter {
        compiler: Weak<ModuleCompiler>,
        dropped: Arc<AtomicBool>,
    }
    impl Drop for Reenter {
        fn drop(&mut self) {
            let Some(compiler) = self.compiler.upgrade() else {
                return;
            };
            let reference = ForwardReference::new(|| {
                Ok(ModuleDefinition::static_module(ModuleMetadata::new::<A>(
                    "Reentry",
                )))
            });
            assert!(compiler.resolveForwardReference(&reference).is_ok());
            self.dropped.store(true, Ordering::Release);
        }
    }
    let c = Arc::new(ModuleCompiler::new(Arc::new(
        ByReferenceModuleOpaqueKeyFactory::default(),
    )));
    let dropped = Arc::new(AtomicBool::new(false));
    let stale = ForwardReference::new({
        let compiler = Arc::downgrade(&c);
        let dropped = dropped.clone();
        move || {
            let mut metadata = ModuleMetadata::new::<A>("Stale");
            metadata.providers.push(NativeProvider::value(
                InjectionToken::of::<Reenter>(),
                "reenter",
                Arc::new(Reenter {
                    compiler: compiler.clone(),
                    dropped: dropped.clone(),
                }),
            ));
            Ok(ModuleDefinition::dynamic_module(metadata))
        }
    });
    c.resolveForwardReference(&stale).unwrap();
    drop(stale);
    assert!(!dropped.load(Ordering::Acquire));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let live = ForwardReference::new(|| {
            Ok(ModuleDefinition::static_module(ModuleMetadata::new::<A>(
                "Live",
            )))
        });
        tx.send(c.resolveForwardReference(&live).is_ok()).unwrap();
    });
    assert!(rx.recv_timeout(Duration::from_secs(3)).unwrap());
    assert!(dropped.load(Ordering::Acquire));
}
