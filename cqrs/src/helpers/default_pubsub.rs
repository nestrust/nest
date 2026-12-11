use std::sync::mpsc::{Receiver, SendError, Sender, channel};

use crate::interfaces::Event;

#[derive(Debug)]
pub struct DefaultPubSub<EventBase: Event> {
    subject: Sender<EventBase>,
}

impl<EventBase: Event> DefaultPubSub<EventBase> {
    pub fn new(subject: Sender<EventBase>) -> Self {
        Self { subject }
    }

    pub fn channel() -> (Self, Receiver<EventBase>) {
        let (subject, receiver) = channel();
        (Self::new(subject), receiver)
    }

    pub fn publish<T>(&self, event: T) -> Result<(), SendError<EventBase>>
    where
        T: Into<EventBase>,
    {
        self.subject.send(event.into())
    }

    pub fn bridge_events_to(&mut self, subject: Sender<EventBase>) {
        self.subject = subject;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct HeroKilledDragonEvent(&'static str);

    #[test]
    fn publish_sends_event_to_subject() {
        let (pubsub, receiver) = DefaultPubSub::<HeroKilledDragonEvent>::channel();

        pubsub
            .publish(HeroKilledDragonEvent("hero-1"))
            .expect("event should publish");

        assert_eq!(
            receiver.recv().expect("event should be received"),
            HeroKilledDragonEvent("hero-1")
        );
    }

    #[test]
    fn bridge_events_to_replaces_subject() {
        let (mut pubsub, old_receiver) = DefaultPubSub::<HeroKilledDragonEvent>::channel();
        let (new_subject, new_receiver) = channel();

        pubsub.bridge_events_to(new_subject);
        pubsub
            .publish(HeroKilledDragonEvent("hero-2"))
            .expect("event should publish");

        assert!(old_receiver.try_recv().is_err());
        assert_eq!(
            new_receiver.recv().expect("event should be bridged"),
            HeroKilledDragonEvent("hero-2")
        );
    }
}
