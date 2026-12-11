use std::any::TypeId;
use std::sync::{Arc, Mutex};

use cqrs::{CommandBus, CqrsError, EventBus, QueryBus};

#[path = "fixtures/errors.rs"]
mod errors;

use errors::{
    FailurePoint, FallibleUnhandledExceptionCommandHandler, UnhandledExceptionCommand,
    UnhandledExceptionCommandHandler, UnhandledExceptionEvent, UnhandledExceptionEventHandler,
    shared_error_calls,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct MissingCommand {
    id: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MissingQuery {
    id: &'static str,
}

#[test]
fn missing_command_handler_returns_not_found_without_publishing_command() {
    let mut command_bus = CommandBus::new();

    let error = command_bus
        .execute::<MissingCommand, ()>(MissingCommand { id: "command-1" })
        .expect_err("missing command handler should return an error");

    match error {
        CqrsError::CommandHandlerNotFound { command_name } => {
            assert!(command_name.ends_with("MissingCommand"));
        }
        other => panic!("expected command handler not found, got {other:?}"),
    }
    assert!(command_bus.published().is_empty());
}

#[test]
fn missing_query_handler_returns_not_found_without_publishing_query() {
    let mut query_bus = QueryBus::new();

    let error = query_bus
        .execute::<MissingQuery, ()>(MissingQuery { id: "query-1" })
        .expect_err("missing query handler should return an error");

    match error {
        CqrsError::QueryHandlerNotFound { query_name } => {
            assert!(query_name.ends_with("MissingQuery"));
        }
        other => panic!("expected query handler not found, got {other:?}"),
    }
    assert!(query_bus.published().is_empty());
}

#[test]
fn fallible_command_handler_errors_are_returned_directly() {
    let calls = shared_error_calls();
    let mut command_bus = CommandBus::new();
    command_bus.bind_fallible::<UnhandledExceptionCommand, (), _>(
        FallibleUnhandledExceptionCommandHandler {
            calls: Arc::clone(&calls),
        },
    );

    let error = command_bus
        .execute::<UnhandledExceptionCommand, ()>(UnhandledExceptionCommand {
            fail_at: FailurePoint::Command,
        })
        .expect_err("fallible command handler errors should be returned");

    assert_eq!(error, CqrsError::InvalidCommandHandler);
    assert_eq!(
        command_bus.published(),
        &[TypeId::of::<UnhandledExceptionCommand>()]
    );
    assert_eq!(
        calls.lock().expect("error calls lock").commands,
        vec![UnhandledExceptionCommand {
            fail_at: FailurePoint::Command,
        }]
    );
}

#[test]
fn errors_fixture_command_publishes_event_and_fallible_event_handler_is_forwarded() {
    let calls = shared_error_calls();
    let event_bus = Arc::new(Mutex::new(EventBus::new()));
    event_bus
        .lock()
        .expect("event bus lock")
        .bind_fallible::<UnhandledExceptionEvent, _>(UnhandledExceptionEventHandler {
            calls: Arc::clone(&calls),
        });

    let mut command_bus = CommandBus::new();
    command_bus.bind::<UnhandledExceptionCommand, (), _>(UnhandledExceptionCommandHandler {
        event_bus: Arc::clone(&event_bus),
        calls: Arc::clone(&calls),
    });

    command_bus
        .execute::<UnhandledExceptionCommand, ()>(UnhandledExceptionCommand {
            fail_at: FailurePoint::Event,
        })
        .expect("command handler should publish event and swallow forwarded handler error");

    assert_eq!(
        command_bus.published(),
        &[TypeId::of::<UnhandledExceptionCommand>()]
    );

    let event_bus = event_bus.lock().expect("event bus lock");
    assert_eq!(
        event_bus.published(),
        &[TypeId::of::<UnhandledExceptionEvent>()]
    );
    assert_eq!(event_bus.unhandled_exceptions().len(), 1);
    assert_eq!(
        event_bus.unhandled_exceptions()[0].exception,
        CqrsError::InvalidSaga
    );
    assert_eq!(
        event_bus.unhandled_exceptions()[0].cause.type_id,
        TypeId::of::<UnhandledExceptionEvent>()
    );

    let calls = calls.lock().expect("error calls lock");
    assert_eq!(
        calls.commands,
        vec![UnhandledExceptionCommand {
            fail_at: FailurePoint::Event,
        }]
    );
    assert_eq!(
        calls.events,
        vec![UnhandledExceptionEvent {
            fail_at: FailurePoint::Event,
        }]
    );
}

#[test]
fn errors_fixture_command_can_publish_saga_failure_event_without_event_handler_error() {
    let calls = shared_error_calls();
    let event_bus = Arc::new(Mutex::new(EventBus::new()));
    event_bus
        .lock()
        .expect("event bus lock")
        .bind_fallible::<UnhandledExceptionEvent, _>(UnhandledExceptionEventHandler {
            calls: Arc::clone(&calls),
        });

    let mut command_bus = CommandBus::new();
    command_bus.bind::<UnhandledExceptionCommand, (), _>(UnhandledExceptionCommandHandler {
        event_bus: Arc::clone(&event_bus),
        calls: Arc::clone(&calls),
    });

    command_bus
        .execute::<UnhandledExceptionCommand, ()>(UnhandledExceptionCommand {
            fail_at: FailurePoint::Saga,
        })
        .expect("saga failure marker event should publish");

    let event_bus = event_bus.lock().expect("event bus lock");
    assert!(event_bus.unhandled_exceptions().is_empty());
    assert_eq!(
        event_bus.published(),
        &[TypeId::of::<UnhandledExceptionEvent>()]
    );
}
