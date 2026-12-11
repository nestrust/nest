use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::EventBus;

mod fixtures;

use fixtures::heroes::{HeroFoundItemEvent, HeroKilledDragonEvent};
use fixtures::sync_event_handlers::{SlowHandlerCalls, UnknownEvent, bind_slow_handlers};

#[test]
fn publish_waits_for_matching_hero_found_item_handler_to_finish() {
    let calls = Arc::new(Mutex::new(SlowHandlerCalls::default()));
    let mut event_bus = EventBus::new();
    bind_slow_handlers(&mut event_bus, Arc::clone(&calls));

    event_bus
        .publish(HeroFoundItemEvent {
            hero_id: "hero1".to_string(),
            item_id: "item1".to_string(),
        })
        .expect("hero found item event should publish");

    let calls = calls.lock().expect("slow handler calls lock");
    assert_eq!(calls.hero_found_item_ended, 1);
    assert_eq!(calls.hero_killed_dragon_ended, 0);
    assert_eq!(calls.hero_killed_dragon2_ended, 0);
}

#[test]
fn publish_waits_for_all_matching_hero_killed_dragon_handlers_to_finish() {
    let calls = Arc::new(Mutex::new(SlowHandlerCalls::default()));
    let mut event_bus = EventBus::new();
    bind_slow_handlers(&mut event_bus, Arc::clone(&calls));

    event_bus
        .publish(HeroKilledDragonEvent {
            hero_id: "hero1".to_string(),
            dragon_id: "dragon1".to_string(),
        })
        .expect("hero killed dragon event should publish");

    let calls = calls.lock().expect("slow handler calls lock");
    assert_eq!(calls.hero_found_item_ended, 0);
    assert_eq!(calls.hero_killed_dragon_ended, 1);
    assert_eq!(calls.hero_killed_dragon2_ended, 1);
}

#[test]
fn unknown_event_returns_without_calling_slow_handlers() {
    let calls = Arc::new(Mutex::new(SlowHandlerCalls::default()));
    let mut event_bus = EventBus::new();
    bind_slow_handlers(&mut event_bus, Arc::clone(&calls));

    event_bus
        .publish(UnknownEvent {
            id: "unknown event".to_string(),
        })
        .expect("unknown event should publish");

    let calls = calls.lock().expect("slow handler calls lock");
    assert_eq!(calls.hero_found_item_ended, 0);
    assert_eq!(calls.hero_killed_dragon_ended, 0);
    assert_eq!(calls.hero_killed_dragon2_ended, 0);
    assert_eq!(event_bus.published(), &[TypeId::of::<UnknownEvent>()]);
}
