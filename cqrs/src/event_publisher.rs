use crate::AsyncContext;
use crate::aggregate_root::AggregateRoot;
use crate::event_bus::EventBus;
use crate::exceptions::CqrsError;
use crate::interfaces::Event;

pub trait Constructor<T> {
    fn construct() -> T;
}

pub struct EventPublisher<'a> {
    event_bus: &'a mut EventBus,
}

impl<'a> EventPublisher<'a> {
    pub fn new(event_bus: &'a mut EventBus) -> Self {
        Self { event_bus }
    }

    pub fn publish<E>(&mut self, event: E) -> Result<(), CqrsError>
    where
        E: Event,
    {
        self.event_bus.publish(event)
    }

    pub fn publish_with_context<E>(
        &mut self,
        event: E,
        async_context: &AsyncContext,
    ) -> Result<(), CqrsError>
    where
        E: Event,
    {
        self.event_bus.publish_with_context(event, async_context)
    }

    pub fn publish_all<E>(&mut self, events: impl IntoIterator<Item = E>) -> Result<(), CqrsError>
    where
        E: Event,
    {
        self.event_bus.publish_all(events)
    }

    pub fn publish_all_with_context<E>(
        &mut self,
        events: impl IntoIterator<Item = E>,
        async_context: &AsyncContext,
    ) -> Result<(), CqrsError>
    where
        E: Event,
    {
        self.event_bus
            .publish_all_with_context(events, async_context)
    }

    pub fn merge_object_context<E>(
        &mut self,
        aggregate_root: &mut AggregateRoot<E>,
    ) -> Result<(), CqrsError>
    where
        E: Event,
    {
        aggregate_root.commit(self.event_bus)
    }

    pub fn merge_object_context_with_context<E>(
        &mut self,
        aggregate_root: &mut AggregateRoot<E>,
        async_context: &AsyncContext,
    ) -> Result<(), CqrsError>
    where
        E: Event,
    {
        aggregate_root.commit_with_context(self.event_bus, async_context)
    }
}
