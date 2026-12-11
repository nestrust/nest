use std::sync::{Arc, Mutex};

use cqrs::{ASYNC_CONTEXT_ATTRIBUTE, AsyncContext, EventBus, EventHandler};

#[derive(Debug, PartialEq, Eq)]
struct ScopedKillDragonCommand {
    hero_id: String,
}

#[derive(Debug, PartialEq, Eq)]
struct ScopedGetHeroesQuery {
    page: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct ScopedHeroKilledDragonEvent {
    hero_id: String,
}

struct RecordingScopedEventHandler {
    contexts: Arc<Mutex<Vec<Option<AsyncContext>>>>,
}

impl EventHandler<ScopedHeroKilledDragonEvent> for RecordingScopedEventHandler {
    fn handle(&self, event: &ScopedHeroKilledDragonEvent) {
        self.contexts
            .lock()
            .expect("contexts lock")
            .push(AsyncContext::of(event));
    }
}

#[test]
fn async_context_attribute_matches_upstream_marker_name() {
    assert_eq!(ASYNC_CONTEXT_ATTRIBUTE, "ASYNC_CONTEXT_ATTRIBUTE");
}

#[test]
fn async_context_ids_are_unique() {
    let first = AsyncContext::new();
    let second = AsyncContext::new();

    assert_ne!(first.id(), second.id());
}

#[test]
fn attach_to_marks_message_as_attached_and_of_returns_context() {
    AsyncContext::detach_all();

    let context = AsyncContext::new();
    let command = ScopedKillDragonCommand {
        hero_id: "hero-1".to_string(),
    };

    assert!(!AsyncContext::is_attached(&command));
    assert_eq!(AsyncContext::of(&command), None);

    context.attach_to(&command);

    assert!(AsyncContext::is_attached(&command));
    assert_eq!(AsyncContext::of(&command), Some(context));

    assert_eq!(AsyncContext::detach_from(&command), Some(context));
    assert!(!AsyncContext::is_attached(&command));
}

#[test]
fn attachments_are_separated_by_message_identity_and_type() {
    AsyncContext::detach_all();

    let first_context = AsyncContext::new();
    let second_context = AsyncContext::new();
    let first_command = ScopedKillDragonCommand {
        hero_id: "hero-1".to_string(),
    };
    let second_command = ScopedKillDragonCommand {
        hero_id: "hero-1".to_string(),
    };
    let query = ScopedGetHeroesQuery { page: 1 };

    first_context.attach_to(&first_command);
    second_context.attach_to(&query);

    assert_eq!(AsyncContext::of(&first_command), Some(first_context));
    assert_eq!(AsyncContext::of(&query), Some(second_context));
    assert_eq!(AsyncContext::of(&second_command), None);

    AsyncContext::detach_all();
}

#[test]
fn merge_copies_attached_context_to_another_message() {
    AsyncContext::detach_all();

    let context = AsyncContext::new();
    let event = ScopedHeroKilledDragonEvent {
        hero_id: "hero-1".to_string(),
    };
    let command = ScopedKillDragonCommand {
        hero_id: "hero-1".to_string(),
    };

    context.attach_to(&event);
    AsyncContext::merge(&event, &command);

    assert_eq!(AsyncContext::of(&event), Some(context));
    assert_eq!(AsyncContext::of(&command), Some(context));

    AsyncContext::detach_all();
}

#[test]
fn merge_is_noop_when_source_has_no_context() {
    AsyncContext::detach_all();

    let event = ScopedHeroKilledDragonEvent {
        hero_id: "hero-1".to_string(),
    };
    let command = ScopedKillDragonCommand {
        hero_id: "hero-1".to_string(),
    };

    AsyncContext::merge(&event, &command);

    assert_eq!(AsyncContext::of(&command), None);
}

#[test]
fn event_bus_publish_with_context_attaches_context_before_handlers_run() {
    AsyncContext::detach_all();

    let contexts = Arc::new(Mutex::new(Vec::new()));
    let mut event_bus = EventBus::new();
    event_bus.bind::<ScopedHeroKilledDragonEvent, _>(RecordingScopedEventHandler {
        contexts: Arc::clone(&contexts),
    });

    let context = AsyncContext::new();
    event_bus
        .publish_with_context(
            ScopedHeroKilledDragonEvent {
                hero_id: "hero-1".to_string(),
            },
            &context,
        )
        .expect("event should publish with context");

    assert_eq!(
        contexts.lock().expect("contexts lock").as_slice(),
        &[Some(context)]
    );

    AsyncContext::detach_all();
}

#[test]
fn event_bus_publish_all_with_context_attaches_context_to_each_event() {
    AsyncContext::detach_all();

    let contexts = Arc::new(Mutex::new(Vec::new()));
    let mut event_bus = EventBus::new();
    event_bus.bind::<ScopedHeroKilledDragonEvent, _>(RecordingScopedEventHandler {
        contexts: Arc::clone(&contexts),
    });

    let context = AsyncContext::new();
    event_bus
        .publish_all_with_context(
            [
                ScopedHeroKilledDragonEvent {
                    hero_id: "hero-1".to_string(),
                },
                ScopedHeroKilledDragonEvent {
                    hero_id: "hero-2".to_string(),
                },
            ],
            &context,
        )
        .expect("events should publish with context");

    assert_eq!(
        contexts.lock().expect("contexts lock").as_slice(),
        &[Some(context), Some(context)]
    );

    AsyncContext::detach_all();
}
