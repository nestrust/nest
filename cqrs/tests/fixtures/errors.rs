use std::sync::{Arc, Mutex};

use cqrs::{CommandHandler, CqrsError, EventBus, FallibleCommandHandler, FallibleEventHandler};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailurePoint {
    Command,
    Event,
    Saga,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnhandledExceptionCommand {
    pub fail_at: FailurePoint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnhandledExceptionEvent {
    pub fail_at: FailurePoint,
}

#[derive(Default)]
pub struct ErrorCalls {
    pub commands: Vec<UnhandledExceptionCommand>,
    pub events: Vec<UnhandledExceptionEvent>,
}

pub type SharedErrorCalls = Arc<Mutex<ErrorCalls>>;

pub struct UnhandledExceptionCommandHandler {
    pub event_bus: Arc<Mutex<EventBus>>,
    pub calls: SharedErrorCalls,
}

impl CommandHandler<UnhandledExceptionCommand, ()> for UnhandledExceptionCommandHandler {
    fn execute(&self, command: &UnhandledExceptionCommand) {
        self.calls
            .lock()
            .expect("error calls lock")
            .commands
            .push(command.clone());

        if command.fail_at != FailurePoint::Command {
            self.event_bus
                .lock()
                .expect("event bus lock")
                .publish(UnhandledExceptionEvent {
                    fail_at: command.fail_at,
                })
                .expect("unhandled exception event should publish");
        }
    }
}

pub struct FallibleUnhandledExceptionCommandHandler {
    pub calls: SharedErrorCalls,
}

impl FallibleCommandHandler<UnhandledExceptionCommand, ()>
    for FallibleUnhandledExceptionCommandHandler
{
    fn execute(&self, command: &UnhandledExceptionCommand) -> Result<(), CqrsError> {
        self.calls
            .lock()
            .expect("error calls lock")
            .commands
            .push(command.clone());

        if command.fail_at == FailurePoint::Command {
            return Err(CqrsError::InvalidCommandHandler);
        }

        Ok(())
    }
}

pub struct UnhandledExceptionEventHandler {
    pub calls: SharedErrorCalls,
}

impl FallibleEventHandler<UnhandledExceptionEvent> for UnhandledExceptionEventHandler {
    fn handle(&self, event: &UnhandledExceptionEvent) -> Result<(), CqrsError> {
        self.calls
            .lock()
            .expect("error calls lock")
            .events
            .push(event.clone());

        if event.fail_at == FailurePoint::Event {
            return Err(CqrsError::InvalidSaga);
        }

        Ok(())
    }
}

pub fn shared_error_calls() -> SharedErrorCalls {
    Arc::new(Mutex::new(ErrorCalls::default()))
}
