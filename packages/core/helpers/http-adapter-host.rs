use crate::injector::{instance_wrapper::Instance, settlement_signal::SettlementSignal};
use std::sync::{Mutex, mpsc};
#[derive(Default)]
struct State {
    adapter: Option<Instance>,
    listening: bool,
    listened: bool,
    initWaiters: Vec<mpsc::Sender<()>>,
    listenWaiters: Vec<mpsc::Sender<()>>,
}
#[derive(Default)]
pub struct HttpAdapterHost {
    state: Mutex<State>,
    init_signal: SettlementSignal,
    listen_signal: SettlementSignal,
}
impl HttpAdapterHost {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn httpAdapter(&self) -> Option<Instance> {
        self.state.lock().unwrap().adapter.clone()
    }
    pub fn set_httpAdapter(&self, adapter: Instance) {
        let previous = {
            let mut s = self.state.lock().unwrap();
            let previous = s.adapter.replace(adapter);
            for tx in s.initWaiters.drain(..) {
                let _ = tx.send(());
            }
            previous
        };
        // Drop old adapter and wake user tasks outside the host mutex.
        self.init_signal.complete();
        drop(previous);
    }
    pub fn init_events(&self) -> mpsc::Receiver<()> {
        let (tx, rx) = mpsc::channel();
        let mut s = self.state.lock().unwrap();
        if s.adapter.is_some() {
            let _ = tx.send(());
        } else {
            s.initWaiters.push(tx);
        }
        rx
    }
    pub fn listen_events(&self) -> mpsc::Receiver<()> {
        let (tx, rx) = mpsc::channel();
        let mut s = self.state.lock().unwrap();
        if !s.listened {
            s.listenWaiters.push(tx);
        }
        rx
    }
    pub fn listening(&self) -> bool {
        self.state.lock().unwrap().listening
    }
    pub fn set_listening(&self, listening: bool) {
        let emit = {
            let mut s = self.state.lock().unwrap();
            s.listening = listening;
            if listening && !s.listened {
                s.listened = true;
                for tx in s.listenWaiters.drain(..) {
                    let _ = tx.send(());
                }
                true
            } else {
                false
            }
        };
        if emit {
            self.listen_signal.complete();
        }
    }
    /// Native equivalent of init$: one replayed initialization event.
    pub async fn init_async(&self) {
        let _ = self.init_signal.asPromise().await;
    }
    /// Native equivalent of listen$: subscribers after the first event see
    /// completion without a value. Subscribe at function call, not first poll.
    pub fn listen_async(&self) -> impl std::future::Future<Output = bool> + '_ {
        let already_listened = self.state.lock().unwrap().listened;
        async move {
            if already_listened {
                false
            } else {
                self.listen_signal.asPromise().await.is_ok()
            }
        }
    }
}
