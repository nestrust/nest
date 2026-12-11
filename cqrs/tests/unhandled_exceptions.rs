use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::{CqrsError, EventBus, EventHandler, FallibleEventHandler};

#[derive(Clone, Debug, PartialEq, Eq)]
struct UnhandledExceptionEvent {
    fail_at: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EventHandledAfterFailure {
    id: usize,
}

struct FailingEventHandler;

impl FallibleEventHandler<UnhandledExceptionEvent> for FailingEventHandler {
    fn handle(&self, event: &UnhandledExceptionEvent) -> Result<(), CqrsError> {
        if event.fail_at == "event" {
            return Err(CqrsError::InvalidSaga);
        }
        Ok(())
    }
}

struct RecordingEventHandler {
    seen: Arc<Mutex<Vec<EventHandledAfterFailure>>>,
}

impl EventHandler<EventHandledAfterFailure> for RecordingEventHandler {
    fn handle(&self, event: &EventHandledAfterFailure) {
        self.seen
            .lock()
            .expect("seen events lock")
            .push(event.clone());
    }
}

#[test]
fn fallible_event_handler_errors_are_forwarded_to_unhandled_exception_bus_by_default() {
    let mut event_bus = EventBus::new();
    event_bus.bind_fallible::<UnhandledExceptionEvent, _>(FailingEventHandler);

    event_bus
        .publish(UnhandledExceptionEvent { fail_at: "event" })
        .expect("default behavior should forward and swallow event handler errors");

    let exceptions = event_bus.unhandled_exceptions();
    assert_eq!(exceptions.len(), 1);
    assert_eq!(
        exceptions[0].cause.type_id,
        TypeId::of::<UnhandledExceptionEvent>()
    );
    assert!(
        exceptions[0]
            .cause
            .type_name
            .ends_with("UnhandledExceptionEvent")
    );
    assert_eq!(exceptions[0].exception, CqrsError::InvalidSaga);
    assert_eq!(
        event_bus.published(),
        &[TypeId::of::<UnhandledExceptionEvent>()]
    );
}

#[test]
fn fallible_event_handler_errors_are_rethrown_when_configured() {
    let mut event_bus = EventBus::with_rethrow_unhandled(true);
    event_bus.bind_fallible::<UnhandledExceptionEvent, _>(FailingEventHandler);

    let error = event_bus
        .publish(UnhandledExceptionEvent { fail_at: "event" })
        .expect_err("rethrow_unhandled should return the handler error");

    assert_eq!(error, CqrsError::InvalidSaga);
    assert!(event_bus.unhandled_exceptions().is_empty());
    assert_eq!(
        event_bus.published(),
        &[TypeId::of::<UnhandledExceptionEvent>()]
    );
}

#[test]
fn publish_all_continues_after_forwarded_event_handler_errors() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut event_bus = EventBus::new();
    event_bus.bind_fallible::<UnhandledExceptionEvent, _>(FailingEventHandler);
    event_bus.bind::<EventHandledAfterFailure, _>(RecordingEventHandler {
        seen: Arc::clone(&seen),
    });

    event_bus
        .publish_all([
            UnhandledExceptionEvent { fail_at: "event" },
            UnhandledExceptionEvent { fail_at: "other" },
        ])
        .expect("publish_all should swallow forwarded handler errors by default");
    event_bus
        .publish(EventHandledAfterFailure { id: 1 })
        .expect("later event should still publish after forwarded error");

    assert_eq!(event_bus.unhandled_exceptions().len(), 1);
    assert_eq!(
        event_bus.published(),
        &[
            TypeId::of::<UnhandledExceptionEvent>(),
            TypeId::of::<UnhandledExceptionEvent>(),
            TypeId::of::<EventHandledAfterFailure>(),
        ]
    );
    assert_eq!(
        seen.lock().expect("seen events lock").as_slice(),
        &[EventHandledAfterFailure { id: 1 }]
    );
}

#[test]
fn publish_all_stops_on_rethrown_event_handler_error() {
    let mut event_bus = EventBus::with_rethrow_unhandled(true);
    event_bus.bind_fallible::<UnhandledExceptionEvent, _>(FailingEventHandler);

    let error = event_bus
        .publish_all([
            UnhandledExceptionEvent { fail_at: "event" },
            UnhandledExceptionEvent { fail_at: "other" },
        ])
        .expect_err("publish_all should stop at a rethrown handler error");

    assert_eq!(error, CqrsError::InvalidSaga);
    assert!(event_bus.unhandled_exceptions().is_empty());
    assert_eq!(
        event_bus.published(),
        &[TypeId::of::<UnhandledExceptionEvent>()]
    );
}
