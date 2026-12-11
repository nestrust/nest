use super::Event;

pub trait EventHandler<E: Event>: Send + Sync {
    fn handle(&self, event: &E);
}

pub trait FallibleEventHandler<E: Event>: Send + Sync {
    fn handle(&self, event: &E) -> Result<(), crate::exceptions::CqrsError>;
}

pub use EventHandler as IEventHandler;
