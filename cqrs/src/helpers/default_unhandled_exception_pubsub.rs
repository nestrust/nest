use std::sync::mpsc::{Receiver, SendError, Sender, channel};

use crate::interfaces::UnhandledExceptionInfo;

#[derive(Debug)]
pub struct DefaultUnhandledExceptionPubSub<Cause, Exception> {
    subject: Sender<UnhandledExceptionInfo<Cause, Exception>>,
}

impl<Cause, Exception> DefaultUnhandledExceptionPubSub<Cause, Exception> {
    pub fn new(subject: Sender<UnhandledExceptionInfo<Cause, Exception>>) -> Self {
        Self { subject }
    }

    pub fn channel() -> (Self, Receiver<UnhandledExceptionInfo<Cause, Exception>>) {
        let (subject, receiver) = channel();
        (Self::new(subject), receiver)
    }

    pub fn publish(
        &self,
        info: UnhandledExceptionInfo<Cause, Exception>,
    ) -> Result<(), SendError<UnhandledExceptionInfo<Cause, Exception>>> {
        self.subject.send(info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Cause(&'static str);

    #[derive(Debug, PartialEq)]
    struct Exception(&'static str);

    #[test]
    fn publish_sends_unhandled_exception_info_to_subject() {
        let (pubsub, receiver) = DefaultUnhandledExceptionPubSub::<Cause, Exception>::channel();

        pubsub
            .publish(UnhandledExceptionInfo {
                cause: Cause("event"),
                exception: Exception("boom"),
            })
            .expect("unhandled exception should publish");

        let info = receiver.recv().expect("info should be received");
        assert_eq!(info.cause, Cause("event"));
        assert_eq!(info.exception, Exception("boom"));
    }
}
