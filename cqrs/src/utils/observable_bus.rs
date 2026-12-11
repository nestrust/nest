use std::sync::mpsc::{self, Receiver, Sender};

pub struct ObservableBus<T> {
    subscribers: Vec<Sender<T>>,
}

impl<T> ObservableBus<T> {
    pub fn new() -> Self {
        Self {
            subscribers: Vec::new(),
        }
    }

    pub fn subscribe(&mut self) -> Receiver<T> {
        let (sender, receiver) = mpsc::channel();
        self.subscribers.push(sender);
        receiver
    }

    pub fn subscriber_count(&self) -> usize {
        self.subscribers.len()
    }
}

impl<T> ObservableBus<T>
where
    T: Clone,
{
    pub fn publish(&mut self, value: T) {
        self.subscribers
            .retain(|subscriber| subscriber.send(value.clone()).is_ok());
    }
}

impl<T> Default for ObservableBus<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishes_to_each_active_subscriber() {
        let mut bus = ObservableBus::new();
        let first = bus.subscribe();
        let second = bus.subscribe();

        bus.publish("event-1".to_string());

        assert_eq!(first.try_recv().expect("first subscriber"), "event-1");
        assert_eq!(second.try_recv().expect("second subscriber"), "event-1");
    }

    #[test]
    fn removes_closed_subscribers_on_publish() {
        let mut bus = ObservableBus::new();
        let closed = bus.subscribe();
        let active = bus.subscribe();
        drop(closed);

        bus.publish(1);

        assert_eq!(active.try_recv().expect("active subscriber"), 1);
        assert_eq!(bus.subscriber_count(), 1);
    }
}
