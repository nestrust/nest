use std::any::TypeId;

use cqrs::{CommandBus, CommandHandler, CqrsError, SagaBus};

#[derive(Clone, Debug, PartialEq, Eq)]
struct DragonDefeatedEvent;

#[derive(Clone, Debug, PartialEq, Eq)]
struct DropAncientItemCommand;

#[derive(Clone, Debug, PartialEq, Eq)]
struct AwardExperienceCommand;

struct MismatchedAwardExperienceHandler;

impl CommandHandler<AwardExperienceCommand, u32> for MismatchedAwardExperienceHandler {
    fn execute(&self, _command: &AwardExperienceCommand) -> u32 {
        100
    }
}

#[test]
fn saga_missing_command_handler_errors_are_captured_by_default() {
    let mut command_bus = CommandBus::new();
    let mut saga_bus = SagaBus::new();
    saga_bus.bind::<DragonDefeatedEvent, DropAncientItemCommand, _>(
        |_event: &DragonDefeatedEvent| Some(DropAncientItemCommand),
    );

    let dispatched = saga_bus
        .execute(&DragonDefeatedEvent, &mut command_bus)
        .expect("unhandled saga command errors should be captured by default");

    assert!(dispatched.is_empty());
    assert!(command_bus.published().is_empty());

    let unhandled = saga_bus.unhandled_exceptions();
    assert_eq!(unhandled.len(), 1);
    assert_eq!(
        unhandled[0].cause.event_type_id,
        TypeId::of::<DragonDefeatedEvent>()
    );
    assert!(
        unhandled[0]
            .cause
            .event_type_name
            .ends_with("DragonDefeatedEvent")
    );
    assert_eq!(
        unhandled[0].cause.command_type_id,
        Some(TypeId::of::<DropAncientItemCommand>())
    );
    assert!(
        unhandled[0]
            .cause
            .command_type_name
            .expect("command type name")
            .ends_with("DropAncientItemCommand")
    );
    assert!(matches!(
        &unhandled[0].exception,
        CqrsError::CommandHandlerNotFound { command_name }
            if command_name.ends_with("DropAncientItemCommand")
    ));
    assert_eq!(saga_bus.unhandled_exception_bus().published().len(), 1);
}

#[test]
fn saga_handler_result_mismatches_are_captured_by_default() {
    let mut command_bus = CommandBus::new();
    command_bus.bind::<AwardExperienceCommand, u32, _>(MismatchedAwardExperienceHandler);

    let mut saga_bus = SagaBus::new();
    saga_bus.bind::<DragonDefeatedEvent, AwardExperienceCommand, _>(
        |_event: &DragonDefeatedEvent| Some(AwardExperienceCommand),
    );

    let dispatched = saga_bus
        .execute(&DragonDefeatedEvent, &mut command_bus)
        .expect("unhandled saga command errors should be captured by default");

    assert!(dispatched.is_empty());
    assert_eq!(
        command_bus.published(),
        &[TypeId::of::<AwardExperienceCommand>()]
    );

    let unhandled = saga_bus.unhandled_exceptions();
    assert_eq!(unhandled.len(), 1);
    assert_eq!(
        unhandled[0].cause.command_type_id,
        Some(TypeId::of::<AwardExperienceCommand>())
    );
    assert_eq!(
        unhandled[0].exception,
        CqrsError::HandlerResultTypeMismatch {
            expected: std::any::type_name::<()>(),
        }
    );
}

#[test]
fn saga_dispatch_errors_are_rethrown_when_configured() {
    let mut command_bus = CommandBus::new();
    let mut saga_bus = SagaBus::with_rethrow_unhandled(true);
    saga_bus.bind::<DragonDefeatedEvent, DropAncientItemCommand, _>(
        |_event: &DragonDefeatedEvent| Some(DropAncientItemCommand),
    );

    let error = saga_bus
        .execute(&DragonDefeatedEvent, &mut command_bus)
        .expect_err("rethrow_unhandled should return the command dispatch error");

    assert!(matches!(
        error,
        CqrsError::CommandHandlerNotFound { command_name }
            if command_name.ends_with("DropAncientItemCommand")
    ));
    assert!(saga_bus.unhandled_exceptions().is_empty());
    assert!(command_bus.published().is_empty());
}

#[test]
fn saga_execute_all_continues_after_captured_dispatch_errors() {
    let mut command_bus = CommandBus::new();
    let mut saga_bus = SagaBus::new();
    saga_bus.bind::<DragonDefeatedEvent, DropAncientItemCommand, _>(
        |_event: &DragonDefeatedEvent| Some(DropAncientItemCommand),
    );

    let dispatched = saga_bus
        .execute_all([DragonDefeatedEvent, DragonDefeatedEvent], &mut command_bus)
        .expect("captured saga errors should not stop execute_all by default");

    assert!(dispatched.is_empty());
    assert_eq!(saga_bus.unhandled_exceptions().len(), 2);
}

#[test]
fn saga_function_errors_are_forwarded_to_unhandled_exception_bus_by_default() {
    let mut command_bus = CommandBus::new();
    let mut saga_bus = SagaBus::new();
    saga_bus.bind_named::<DragonDefeatedEvent, DropAncientItemCommand, _>(
        "on_error",
        |_event: &DragonDefeatedEvent| Err(CqrsError::InvalidSaga),
    );

    let dispatched = saga_bus
        .execute(&DragonDefeatedEvent, &mut command_bus)
        .expect("saga function errors should be captured by default");

    assert!(dispatched.is_empty());
    let unhandled = saga_bus.unhandled_exceptions();
    assert_eq!(unhandled.len(), 1);
    assert_eq!(unhandled[0].cause.saga_name, "on_error");
    assert_eq!(unhandled[0].cause.command_type_id, None);
    assert_eq!(unhandled[0].cause.command_type_name, None);
    assert_eq!(unhandled[0].exception, CqrsError::InvalidSaga);
}

#[test]
fn saga_function_errors_are_rethrown_when_configured() {
    let mut command_bus = CommandBus::new();
    let mut saga_bus = SagaBus::with_rethrow_unhandled(true);
    saga_bus.bind_fallible::<DragonDefeatedEvent, DropAncientItemCommand, _>(
        |_event: &DragonDefeatedEvent| Err(CqrsError::InvalidSaga),
    );

    let error = saga_bus
        .execute(&DragonDefeatedEvent, &mut command_bus)
        .expect_err("rethrow_unhandled should return saga function errors");

    assert_eq!(error, CqrsError::InvalidSaga);
    assert!(saga_bus.unhandled_exceptions().is_empty());
}
