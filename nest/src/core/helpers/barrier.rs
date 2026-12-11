//! Source: nestjs-upstream/packages/core/helpers/barrier.ts.

use std::sync::{Arc, Condvar, Mutex};

#[derive(Debug, Clone)]
pub struct Barrier {
    state: Arc<(Mutex<BarrierState>, Condvar)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BarrierState {
    current_count: usize,
    target_count: usize,
    resolved: bool,
}

impl Barrier {
    pub fn new(target_count: usize) -> Self {
        let resolved = target_count == 0;
        Self {
            state: Arc::new((
                Mutex::new(BarrierState {
                    current_count: 0,
                    target_count,
                    resolved,
                }),
                Condvar::new(),
            )),
        }
    }

    pub fn signal(&self) {
        let (lock, cvar) = &*self.state;
        let mut state = lock.lock().expect("barrier mutex poisoned");
        state.current_count += 1;
        if state.current_count == state.target_count {
            state.resolved = true;
            cvar.notify_all();
        }
    }

    pub fn wait(&self) {
        let (lock, cvar) = &*self.state;
        let mut state = lock.lock().expect("barrier mutex poisoned");
        while !state.resolved {
            state = cvar.wait(state).expect("barrier mutex poisoned");
        }
    }

    pub fn signal_and_wait(&self) {
        self.signal();
        self.wait();
    }

    pub fn current_count(&self) -> usize {
        self.state
            .0
            .lock()
            .expect("barrier mutex poisoned")
            .current_count
    }

    pub fn is_resolved(&self) -> bool {
        self.state
            .0
            .lock()
            .expect("barrier mutex poisoned")
            .resolved
    }
}
