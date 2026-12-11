use super::{Command, Event};

pub type Saga<E, C> = Box<dyn Fn(&E) -> Option<C> + Send + Sync>;

pub trait ISaga<EventBase: Event, CommandBase: Command>: Send + Sync {
    fn handle(&self, event: &EventBase) -> Option<CommandBase>;
}

impl<EventBase, CommandBase, F> ISaga<EventBase, CommandBase> for F
where
    EventBase: Event,
    CommandBase: Command,
    F: Fn(&EventBase) -> Option<CommandBase> + Send + Sync,
{
    fn handle(&self, event: &EventBase) -> Option<CommandBase> {
        self(event)
    }
}

pub trait IFallibleSaga<EventBase: Event, CommandBase: Command>: Send + Sync {
    fn handle(
        &self,
        event: &EventBase,
    ) -> Result<Option<CommandBase>, crate::exceptions::CqrsError>;
}

impl<EventBase, CommandBase, F> IFallibleSaga<EventBase, CommandBase> for F
where
    EventBase: Event,
    CommandBase: Command,
    F: Fn(&EventBase) -> Result<Option<CommandBase>, crate::exceptions::CqrsError> + Send + Sync,
{
    fn handle(
        &self,
        event: &EventBase,
    ) -> Result<Option<CommandBase>, crate::exceptions::CqrsError> {
        self(event)
    }
}
