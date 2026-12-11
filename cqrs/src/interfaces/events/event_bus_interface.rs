use super::Event;

pub trait IEventBus<E: Event>: Send + Sync {
    fn publish(&mut self, event: E);

    fn publish_all<I>(&mut self, events: I)
    where
        I: IntoIterator<Item = E>,
    {
        for event in events {
            self.publish(event);
        }
    }
}
