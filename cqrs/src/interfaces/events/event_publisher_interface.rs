use std::any::Any;

use super::Event;

pub trait IEventPublisher<EventBase: Event>: Send + Sync {
    type Output;

    fn publish(
        &mut self,
        event: EventBase,
        dispatcher_context: Option<&dyn Any>,
        async_context: Option<&dyn Any>,
    ) -> Self::Output;

    fn publish_all<I>(
        &mut self,
        events: I,
        dispatcher_context: Option<&dyn Any>,
        async_context: Option<&dyn Any>,
    ) -> Vec<Self::Output>
    where
        I: IntoIterator<Item = EventBase>,
    {
        events
            .into_iter()
            .map(|event| self.publish(event, dispatcher_context, async_context))
            .collect()
    }
}
