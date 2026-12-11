use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cqrs::{EventBus, EventHandler};

use crate::fixtures::heroes::{HeroFoundItemEvent, HeroKilledDragonEvent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownEvent {
    pub id: String,
}

#[derive(Default)]
pub struct SlowHandlerCalls {
    pub hero_found_item_ended: usize,
    pub hero_killed_dragon_ended: usize,
    pub hero_killed_dragon2_ended: usize,
}

pub type SharedSlowHandlerCalls = Arc<Mutex<SlowHandlerCalls>>;

pub struct HeroFoundItemSlowHandler {
    pub calls: SharedSlowHandlerCalls,
}

impl EventHandler<HeroFoundItemEvent> for HeroFoundItemSlowHandler {
    fn handle(&self, _event: &HeroFoundItemEvent) {
        wait_immediate();
        self.calls
            .lock()
            .expect("slow handler calls lock")
            .hero_found_item_ended += 1;
    }
}

pub struct HeroKilledDragonSlowHandler {
    pub calls: SharedSlowHandlerCalls,
}

impl EventHandler<HeroKilledDragonEvent> for HeroKilledDragonSlowHandler {
    fn handle(&self, _event: &HeroKilledDragonEvent) {
        wait_immediate();
        self.calls
            .lock()
            .expect("slow handler calls lock")
            .hero_killed_dragon_ended += 1;
    }
}

pub struct HeroKilledDragon2SlowHandler {
    pub calls: SharedSlowHandlerCalls,
}

impl EventHandler<HeroKilledDragonEvent> for HeroKilledDragon2SlowHandler {
    fn handle(&self, _event: &HeroKilledDragonEvent) {
        wait_immediate();
        self.calls
            .lock()
            .expect("slow handler calls lock")
            .hero_killed_dragon2_ended += 1;
    }
}

pub fn bind_slow_handlers(event_bus: &mut EventBus, calls: SharedSlowHandlerCalls) {
    event_bus.bind::<HeroFoundItemEvent, _>(HeroFoundItemSlowHandler {
        calls: Arc::clone(&calls),
    });
    event_bus.bind::<HeroKilledDragonEvent, _>(HeroKilledDragonSlowHandler {
        calls: Arc::clone(&calls),
    });
    event_bus.bind::<HeroKilledDragonEvent, _>(HeroKilledDragon2SlowHandler { calls });
}

fn wait_immediate() {
    thread::sleep(Duration::from_millis(1));
}
