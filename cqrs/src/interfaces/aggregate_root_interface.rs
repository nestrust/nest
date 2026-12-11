use super::events::Event;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AggregateApplyOptions {
    pub from_history: bool,
    pub skip_handler: bool,
}

pub trait IAggregateRoot<EventBase: Event>: Send {
    fn auto_commit(&self) -> bool;

    fn set_auto_commit(&mut self, auto_commit: bool);

    fn publish(&mut self, event: EventBase);

    fn publish_all<I>(&mut self, events: I)
    where
        I: IntoIterator<Item = EventBase>,
    {
        for event in events {
            self.publish(event);
        }
    }

    fn commit(&mut self);

    fn uncommit(&mut self);

    fn get_uncommitted_events(&self) -> &[EventBase];

    fn load_from_history<I>(&mut self, history: I)
    where
        I: IntoIterator<Item = EventBase>;

    fn apply(&mut self, event: EventBase, options: AggregateApplyOptions);
}
