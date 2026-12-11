use crate::injector::module::Module;
use crate::injector::modules_container::ModulesContainer;
use std::{sync::Arc, thread};
#[test]
fn module_order_and_lookup() {
    let c = ModulesContainer::new();
    let a = Module::new::<u8>("A");
    let b = Module::new::<u16>("B");
    c.set("a", a.clone());
    c.set("b", b.clone());
    assert!(Arc::ptr_eq(&a, &c.getById(a.id()).unwrap()));
    assert_eq!(
        c.values().iter().map(|m| m.name()).collect::<Vec<_>>(),
        ["A", "B"]
    );
    assert!(c.delete("a").is_some());
    assert!(Arc::ptr_eq(&b, &c.get("b").unwrap()));
    assert_ne!(c.applicationId(), ModulesContainer::new().applicationId());
}
#[test]
fn rpc_replay_and_live_targets() {
    let c = ModulesContainer::new();
    c.addRpcTarget(Arc::new(1u32));
    let subscription = c.getRpcTargetRegistry().subscribe();
    assert_eq!(*subscription.recv().unwrap().downcast::<u32>().unwrap(), 1);
    thread::scope(|s| {
        s.spawn(|| c.addRpcTarget(Arc::new(2u32)));
    });
    assert_eq!(*subscription.recv().unwrap().downcast::<u32>().unwrap(), 2);
    let replay = c.getRpcTargetRegistry().subscribe();
    assert_eq!(*replay.recv().unwrap().downcast::<u32>().unwrap(), 1);
    assert_eq!(*replay.recv().unwrap().downcast::<u32>().unwrap(), 2);
}

#[test]
fn application_id_is_nonempty_and_stable() {
    let c = ModulesContainer::new();
    assert!(!c.applicationId().is_empty());
    let original = c.applicationId().to_owned();
    c.set("a", Module::new::<u8>("A"));
    assert_eq!(c.applicationId(), original);
    assert_ne!(c.applicationId(), ModulesContainer::new().applicationId());
}
#[test]
fn absent_module_id_returns_none() {
    let c = ModulesContainer::new();
    c.set("a", Module::new::<u8>("A"));
    assert!(c.getById("non-existent").is_none());
}
#[test]
fn subscribers_receive_targets_added_after_subscription() {
    use crate::injector::instance_wrapper::Instance;
    use std::time::Duration;
    let c = ModulesContainer::new();
    let sub = c.getRpcTargetRegistry().subscribe();
    let target: Instance = Arc::new("test");
    c.addRpcTarget(target.clone());
    assert!(Arc::ptr_eq(
        &sub.recv_timeout(Duration::from_secs(1)).unwrap(),
        &target
    ));
}

#[test]
fn map_replacement_deletion_reinsertion_and_snapshot_iteration() {
    let c = ModulesContainer::new();
    assert!(c.is_empty());
    let a = Module::new::<u8>("A");
    let b = Module::new::<u16>("B");
    let replacement = Module::new::<u32>("Replacement");
    assert!(c.set("a", a.clone()).is_none());
    assert!(c.set("b", b.clone()).is_none());
    assert!(Arc::ptr_eq(&c.set("a", replacement.clone()).unwrap(), &a));
    assert!(c.getById(a.id()).is_none());
    assert!(Arc::ptr_eq(
        &c.getById(replacement.id()).unwrap(),
        &replacement
    ));
    assert_eq!(c.keys(), ["a", "b"]);
    assert_eq!(c.size(), 2);
    assert!(c.has("a"));
    assert!(c.delete("missing").is_none());
    assert!(Arc::ptr_eq(&c.delete("a").unwrap(), &replacement));
    assert!(!c.has("a"));
    c.set("a", a.clone());
    assert_eq!(c.keys(), ["b", "a"]);
    let mut observed = Vec::new();
    c.forEach(|module, key, registry| {
        observed.push((key.to_owned(), module.name().to_owned()));
        registry.set("c", replacement.clone());
    });
    assert_eq!(
        observed,
        [("b".into(), "B".into()), ("a".into(), "A".into())]
    );
    assert_eq!(
        (&c).into_iter().map(|(k, _)| k).collect::<Vec<_>>(),
        ["b", "a", "c"]
    );
    c.clear();
    assert!(c.is_empty());
    assert!(c.getById(b.id()).is_none());
}

#[test]
fn rpc_unsubscribe_releases_registration_without_publication() {
    let c = ModulesContainer::new();
    let registry = c.getRpcTargetRegistry();
    let first = registry.subscribe();
    let second = registry.subscribe();
    assert_eq!(registry.subscriber_count(), 2);
    first.unsubscribe();
    assert_eq!(registry.subscriber_count(), 1);
    drop(second);
    assert_eq!(registry.subscriber_count(), 0);
    for _ in 0..1000 {
        drop(registry.subscribe());
    }
    assert_eq!(registry.subscriber_count(), 0);
}

#[test]
fn rpc_replay_live_transition_is_lossless_under_concurrent_publication() {
    use std::sync::Barrier;
    use std::time::Duration;
    let c = ModulesContainer::new();
    let registry = c.getRpcTargetRegistry();
    c.addRpcTarget(Arc::new(usize::MAX));
    let barrier = Barrier::new(9);
    let (early, late) = thread::scope(|s| {
        let early = registry.subscribe();
        for worker in 0usize..8 {
            let barrier = &barrier;
            let c = &c;
            s.spawn(move || {
                barrier.wait();
                for index in 0..64 {
                    c.addRpcTarget(Arc::new(worker * 64 + index));
                }
            });
        }
        barrier.wait();
        let late = registry.subscribe();
        (early, late)
    });
    let read = |sub: &crate::injector::modules_container::RpcTargetSubscription| {
        (0..513)
            .map(|_| {
                *sub.recv_timeout(Duration::from_secs(2))
                    .unwrap()
                    .downcast::<usize>()
                    .unwrap()
            })
            .collect::<Vec<_>>()
    };
    let first = read(&early);
    assert_eq!(first, read(&late));
    assert_eq!(first, read(&registry.subscribe()));
    assert_eq!(first[0], usize::MAX);
    let mut sorted = first[1..].to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, (0..512).collect::<Vec<_>>());
    assert!(early.try_recv().is_err());
    assert!(late.try_recv().is_err());
}

#[test]
fn rpc_registry_is_application_local_and_disconnects_after_last_owner() {
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;
    let a = ModulesContainer::new();
    let b = ModulesContainer::new();
    let registry = a.getRpcTargetRegistry();
    let sub_a = registry.subscribe();
    let sub_b = b.getRpcTargetRegistry().subscribe();
    a.addRpcTarget(Arc::new(42u32));
    assert_eq!(
        *sub_a
            .recv_timeout(Duration::from_secs(1))
            .unwrap()
            .downcast::<u32>()
            .unwrap(),
        42
    );
    assert!(sub_b.try_recv().is_err());
    drop(a);
    assert_eq!(
        sub_a.recv_timeout(Duration::from_millis(20)).unwrap_err(),
        RecvTimeoutError::Timeout
    );
    drop(registry);
    assert_eq!(
        sub_a.recv_timeout(Duration::from_secs(1)).unwrap_err(),
        RecvTimeoutError::Disconnected
    );
}

#[test]
fn concurrent_registry_insertions_and_lookup_preserve_all_modules() {
    use std::collections::HashSet;
    use std::sync::Barrier;
    let c = ModulesContainer::new();
    let barrier = Barrier::new(8);
    thread::scope(|s| {
        for worker in 0..8 {
            let c = &c;
            let barrier = &barrier;
            s.spawn(move || {
                barrier.wait();
                for index in 0..32 {
                    let key = format!("{worker}:{index}");
                    let module = Module::new::<u32>(&key);
                    assert!(c.set(key.clone(), module.clone()).is_none());
                    assert!(Arc::ptr_eq(&c.get(&key).unwrap(), &module));
                    assert!(Arc::ptr_eq(&c.getById(module.id()).unwrap(), &module));
                }
            });
        }
    });
    let keys: HashSet<_> = c.keys().into_iter().collect();
    assert_eq!(keys.len(), 256);
    assert_eq!(c.len(), 256);
    assert_eq!(c.entries().len(), 256);
}

#[test]
fn concurrent_application_ids_are_unique() {
    use std::collections::HashSet;
    let ids = thread::scope(|s| {
        (0..8)
            .map(|_| {
                s.spawn(|| {
                    (0..128)
                        .map(|_| ModulesContainer::default().applicationId().to_owned())
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 1024);
}
