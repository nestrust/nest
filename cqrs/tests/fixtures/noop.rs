use std::sync::{Arc, Mutex};

use cqrs::{EventBus, EventHandler};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoopEvent;

#[derive(Default)]
pub struct NoopCalls {
    pub events: Vec<NoopEvent>,
}

pub type SharedNoopCalls = Arc<Mutex<NoopCalls>>;

pub struct NoopHandler {
    pub calls: SharedNoopCalls,
}

impl EventHandler<NoopEvent> for NoopHandler {
    fn handle(&self, event: &NoopEvent) {
        self.calls
            .lock()
            .expect("noop calls lock")
            .events
            .push(event.clone());
    }
}

pub fn bind_noop_handler(event_bus: &mut EventBus, calls: SharedNoopCalls) {
    event_bus.bind::<NoopEvent, _>(NoopHandler { calls });
}
