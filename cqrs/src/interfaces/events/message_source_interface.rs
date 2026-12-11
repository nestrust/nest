use super::Event;

pub trait IMessageSource<EventBase: Event>: Send + Sync {
    fn bridge_events_to(&mut self, sink: &mut dyn FnMut(EventBase));
}
