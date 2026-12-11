use super::Event;

pub trait EventIdProvider<EventBase: Event>: Send + Sync {
    fn get_event_id(&self) -> Option<&str>;
}
