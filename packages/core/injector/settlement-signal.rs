use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, Weak};
use std::task::{Context, Poll, Waker};

pub type SettlementResult = Result<(), Arc<str>>;
#[derive(Clone)]
pub struct SettlementSignalRef {
    pub id: String,
    pub settlementSignal: Option<Weak<SettlementSignal>>,
}
#[derive(Default)]
struct State {
    refs: HashMap<String, SettlementSignalRef>,
    result: Option<SettlementResult>,
    waiters: HashMap<u64, Waker>,
    next_waiter: u64,
}
/// Result is published once and all asynchronous waiters observe it.
/// Weak edges avoid keeping a cyclic provider graph alive.
#[derive(Default)]
pub struct SettlementSignal {
    state: Mutex<State>,
}
impl SettlementSignal {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn complete(&self) {
        self.markSettled(Ok(()));
    }
    pub fn error(&self, err: impl Into<Arc<str>>) {
        self.markSettled(Err(err.into()));
    }
    pub async fn asPromise(&self) -> SettlementResult {
        SettlementWaiter {
            signal: self,
            id: None,
        }
        .await
    }
    /// Number of pending registrations, primarily for diagnostics and regression tests.
    pub fn pending_waiter_count(&self) -> usize {
        self.state.lock().unwrap().waiters.len()
    }
    pub fn insertRef(&self, reference: SettlementSignalRef) {
        let mut state = self.state.lock().unwrap();
        if state.result.is_none() {
            state.refs.insert(reference.id.clone(), reference);
        }
    }
    pub fn isCycle(&self, wrapperId: &str) -> bool {
        self.waitsOn(wrapperId, &mut HashSet::new())
    }
    fn markSettled(&self, result: SettlementResult) {
        let waiters = {
            let mut state = self.state.lock().unwrap();
            if state.result.is_some() {
                return;
            }
            state.result = Some(result);
            state.refs.clear();
            std::mem::take(&mut state.waiters)
        };
        // A panicking application-supplied Waker must not prevent other tasks
        // from receiving the published result or undo provider publication.
        for waiter in waiters.into_values() {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| waiter.wake()));
        }
    }
    fn waitsOn(&self, wrapperId: &str, visited: &mut HashSet<usize>) -> bool {
        // Iterative DFS avoids overflowing a small OS-thread stack. Retain
        // visited Arc allocations until the query returns to prevent pointer
        // identity reuse while concurrent callers release signals. Only one
        // node lock is held at a time; no callback or await under it.
        // This is a per-node snapshot of an evolving wait graph, not a
        // transaction across all nodes. Injector owns load/edge publication.
        let mut pending = Vec::new();
        let mut retained = Vec::new();
        let mut current = self;
        loop {
            if visited.insert(current as *const Self as usize) {
                let state = current.state.lock().unwrap();
                if state.result.is_none() {
                    if state.refs.contains_key(wrapperId) {
                        return true;
                    }
                    pending.extend(state.refs.values().filter_map(|reference| {
                        reference.settlementSignal.as_ref().and_then(Weak::upgrade)
                    }));
                }
            }
            let Some(next) = pending.pop() else {
                return false;
            };
            retained.push(next);
            current = retained.last().unwrap();
        }
    }
}

// Register each future independently, including multiple futures polled with the
// same Waker (join_all). Dropping a pending future removes just its registration.
struct SettlementWaiter<'a> {
    signal: &'a SettlementSignal,
    id: Option<u64>,
}
impl Future for SettlementWaiter<'_> {
    type Output = SettlementResult;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let waiter = self.get_mut();
        // Waker clone/drop may execute user-supplied RawWaker code; do that outside the lock.
        let waker = cx.waker().clone();
        let (result, previous) = {
            let mut state = waiter.signal.state.lock().unwrap();
            if let Some(result) = state.result.clone() {
                let previous = waiter.id.take().and_then(|id| state.waiters.remove(&id));
                (Poll::Ready(result), previous)
            } else {
                let id = *waiter.id.get_or_insert_with(|| {
                    let id = state.next_waiter;
                    state.next_waiter = id.checked_add(1).expect("settlement waiter id exhausted");
                    id
                });
                (Poll::Pending, state.waiters.insert(id, waker))
            }
        };
        drop(previous);
        result
    }
}
impl Drop for SettlementWaiter<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            let previous = self.signal.state.lock().unwrap().waiters.remove(&id);
            drop(previous);
        }
    }
}
