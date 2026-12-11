use crate::injector::settlement_signal::{SettlementSignal, SettlementSignalRef};
use crate::unit_tests::support::executor::{assert_pending, block_on};
use std::{sync::Arc, thread};
fn link(from: &SettlementSignal, to: &Arc<SettlementSignal>, id: &str) {
    from.insertRef(SettlementSignalRef {
        id: id.into(),
        settlementSignal: Some(Arc::downgrade(to)),
    });
}
#[test]
fn detects_direct_and_transitive_edges() {
    let a = Arc::new(SettlementSignal::new());
    let b = Arc::new(SettlementSignal::new());
    let c = Arc::new(SettlementSignal::new());
    link(&a, &b, "b");
    link(&b, &c, "c");
    assert!(a.isCycle("b"));
    assert!(a.isCycle("c"));
    assert!(!a.isCycle("z"));
    b.complete();
    assert!(!a.isCycle("c"));
    a.complete();
    assert!(!a.isCycle("b"));
}
#[test]
fn loops_terminate_and_settled_refs_are_ignored() {
    let a = Arc::new(SettlementSignal::new());
    let b = Arc::new(SettlementSignal::new());
    link(&a, &b, "b");
    link(&b, &a, "a");
    assert!(!a.isCycle("unknown"));
    a.error("failed");
    link(&a, &b, "b");
    assert!(!a.isCycle("b"));
    assert_eq!(block_on(a.asPromise()).unwrap_err().as_ref(), "failed");
}
#[test]
fn first_result_wins() {
    let s = SettlementSignal::new();
    assert_pending(s.asPromise());
    s.error("failure");
    s.complete();
    assert!(block_on(s.asPromise()).is_err());
}
#[test]
fn concurrent_waiters_all_receive_error() {
    let signal = SettlementSignal::new();
    thread::scope(|s| {
        for _ in 0..12 {
            s.spawn(|| {
                assert_eq!(
                    block_on(signal.asPromise()).unwrap_err().as_ref(),
                    "factory failed"
                )
            });
        }
        signal.error("factory failed");
    });
}
#[test]
fn complete_wakes_all() {
    let signal = SettlementSignal::new();
    thread::scope(|s| {
        for _ in 0..12 {
            s.spawn(|| block_on(signal.asPromise()).unwrap());
        }
        signal.complete();
    });
}

#[test]
fn dropping_waiters_releases_registrations_even_with_same_waker() {
    use std::{
        future::Future,
        task::{Context, Waker},
    };
    let signal = SettlementSignal::new();
    let mut first = Box::pin(signal.asPromise());
    let mut second = Box::pin(signal.asPromise());
    let mut cx = Context::from_waker(Waker::noop());
    assert!(first.as_mut().poll(&mut cx).is_pending());
    assert!(second.as_mut().poll(&mut cx).is_pending());
    assert_eq!(signal.pending_waiter_count(), 2);
    drop(first);
    assert_eq!(signal.pending_waiter_count(), 1);
    signal.complete();
    assert!(second.as_mut().poll(&mut cx).is_ready());
    assert_eq!(signal.pending_waiter_count(), 0);
}

#[test]
fn repeated_cancellation_does_not_retain_wakers() {
    use std::{
        future::Future,
        task::{Context, Wake, Waker},
    };
    struct Waiter;
    impl Wake for Waiter {
        fn wake(self: Arc<Self>) {}
    }
    let signal = Arc::new(SettlementSignal::new());
    thread::scope(|s| {
        for _ in 0..8 {
            let signal = signal.clone();
            s.spawn(move || {
                for _ in 0..200 {
                    let wake = Arc::new(Waiter);
                    let waker = Waker::from(wake.clone());
                    let mut cx = Context::from_waker(&waker);
                    let mut waiter = Box::pin(signal.asPromise());
                    assert!(waiter.as_mut().poll(&mut cx).is_pending());
                    drop(waiter);
                    drop(waker);
                    assert_eq!(Arc::strong_count(&wake), 1);
                }
            });
        }
    });
    assert_eq!(signal.pending_waiter_count(), 0);
    signal.complete();
    block_on(signal.asPromise()).unwrap();
}

// Direct ports of each upstream case, including actual weak-edge release
// (rather than inferring it from isCycle returning false).
#[test]
fn releases_refs_when_completed() {
    let signal = SettlementSignal::new();
    let target = Arc::new(SettlementSignal::new());
    link(&signal, &target, "target");
    assert_eq!(Arc::weak_count(&target), 1);
    signal.complete();
    assert_eq!(Arc::weak_count(&target), 0);
    assert_eq!(block_on(signal.asPromise()), Ok(()));
}

#[test]
fn releases_refs_when_failed() {
    let signal = SettlementSignal::new();
    let target = Arc::new(SettlementSignal::new());
    link(&signal, &target, "target");
    assert_eq!(Arc::weak_count(&target), 1);
    signal.error("failed");
    assert_eq!(Arc::weak_count(&target), 0);
    assert_eq!(block_on(signal.asPromise()).unwrap_err().as_ref(), "failed");
}

#[test]
fn ignores_new_refs_after_settlement() {
    let target = Arc::new(SettlementSignal::new());
    for fail in [false, true] {
        let signal = SettlementSignal::new();
        if fail {
            signal.error("failed");
        } else {
            signal.complete();
        }
        link(&signal, &target, "target");
        assert_eq!(Arc::weak_count(&target), 0);
        assert!(!signal.isCycle("target"));
    }
}

#[test]
fn direct_ref_without_live_target_is_still_detectable() {
    let signal = SettlementSignal::new();
    let target = Arc::new(SettlementSignal::new());
    link(&signal, &target, "target");
    assert!(signal.isCycle("target"));
    drop(target);
    assert!(signal.isCycle("target"));
    assert!(!signal.isCycle("unknown"));
    signal.insertRef(SettlementSignalRef {
        id: "id-only".into(),
        settlementSignal: None,
    });
    assert!(signal.isCycle("id-only"));
}

#[test]
fn replaces_ref_by_wrapper_id() {
    let signal = SettlementSignal::new();
    let original = Arc::new(SettlementSignal::new());
    let replacement = Arc::new(SettlementSignal::new());
    original.insertRef(SettlementSignalRef {
        id: "old-leaf".into(),
        settlementSignal: None,
    });
    replacement.insertRef(SettlementSignalRef {
        id: "new-leaf".into(),
        settlementSignal: None,
    });
    link(&signal, &original, "same");
    assert!(signal.isCycle("old-leaf"));
    link(&signal, &replacement, "same");
    assert_eq!(Arc::weak_count(&original), 0);
    assert!(!signal.isCycle("old-leaf"));
    assert!(signal.isCycle("new-leaf"));
}

#[test]
fn deep_wait_graph_and_back_edge_use_bounded_thread_stack() {
    thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            let nodes: Vec<_> = (0..8192)
                .map(|_| Arc::new(SettlementSignal::new()))
                .collect();
            for (i, pair) in nodes.windows(2).enumerate() {
                link(&pair[0], &pair[1], &format!("node-{}", i + 1));
            }
            link(nodes.last().unwrap(), &nodes[0], "root");
            assert!(nodes[0].isCycle("node-8191"));
            assert!(!nodes[0].isCycle("unrelated"));
            nodes[4096].complete();
            assert!(!nodes[0].isCycle("node-8191"));
            assert!(nodes[0].isCycle("node-4096"));
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn racing_completion_and_error_publish_one_result() {
    let signal = Arc::new(SettlementSignal::new());
    let gate = std::sync::Barrier::new(16);
    thread::scope(|s| {
        let handles: Vec<_> = (0..16)
            .map(|i| {
                let signal = &signal;
                let gate = &gate;
                s.spawn(move || {
                    gate.wait();
                    if i == 0 {
                        signal.complete();
                    }
                    if i == 1 {
                        signal.error("failure");
                    }
                    block_on(signal.asPromise())
                })
            })
            .collect();
        let actual = block_on(signal.asPromise());
        for handle in handles {
            assert_eq!(handle.join().unwrap(), actual);
        }
    });
    assert_eq!(signal.pending_waiter_count(), 0);
}

#[test]
fn waker_reentry_and_panicking_waker_do_not_starve_other_waiters() {
    use std::{
        future::Future,
        sync::atomic::{AtomicUsize, Ordering},
        task::{Context, Wake, Waker},
    };
    struct Reentrant {
        signal: Arc<SettlementSignal>,
        count: AtomicUsize,
    }
    impl Wake for Reentrant {
        fn wake(self: Arc<Self>) {
            assert_eq!(self.signal.pending_waiter_count(), 0);
            assert!(!self.signal.isCycle("other"));
            self.count.fetch_add(1, Ordering::SeqCst);
        }
    }
    struct Panics;
    impl Wake for Panics {
        fn wake(self: Arc<Self>) {
            panic!("intentional wake panic");
        }
    }
    let signal = Arc::new(SettlementSignal::new());
    let reentrant = Arc::new(Reentrant {
        signal: signal.clone(),
        count: AtomicUsize::new(0),
    });
    let good = Waker::from(reentrant.clone());
    let bad = Waker::from(Arc::new(Panics));
    let mut a = Box::pin(signal.asPromise());
    let mut b = Box::pin(signal.asPromise());
    assert!(
        a.as_mut()
            .poll(&mut Context::from_waker(&good))
            .is_pending()
    );
    assert!(b.as_mut().poll(&mut Context::from_waker(&bad)).is_pending());
    signal.complete();
    assert_eq!(reentrant.count.load(Ordering::SeqCst), 1);
    assert_eq!(
        a.as_mut().poll(&mut Context::from_waker(&good)),
        std::task::Poll::Ready(Ok(()))
    );
    assert_eq!(
        b.as_mut().poll(&mut Context::from_waker(&bad)),
        std::task::Poll::Ready(Ok(()))
    );
}
