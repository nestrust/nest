use std::sync::mpsc::{Receiver, SendError, Sender, channel};

use crate::interfaces::Query;

#[derive(Debug)]
pub struct DefaultQueryPubSub<QueryBase: Query> {
    subject: Sender<QueryBase>,
}

impl<QueryBase: Query> DefaultQueryPubSub<QueryBase> {
    pub fn new(subject: Sender<QueryBase>) -> Self {
        Self { subject }
    }

    pub fn channel() -> (Self, Receiver<QueryBase>) {
        let (subject, receiver) = channel();
        (Self::new(subject), receiver)
    }

    pub fn publish<T>(&self, query: T) -> Result<(), SendError<QueryBase>>
    where
        T: Into<QueryBase>,
    {
        self.subject.send(query.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct GetHeroQuery(&'static str);

    #[test]
    fn publish_sends_query_to_subject() {
        let (pubsub, receiver) = DefaultQueryPubSub::<GetHeroQuery>::channel();

        pubsub
            .publish(GetHeroQuery("hero-1"))
            .expect("query should publish");

        assert_eq!(
            receiver.recv().expect("query should be received"),
            GetHeroQuery("hero-1")
        );
    }
}
