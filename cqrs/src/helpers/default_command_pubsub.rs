use std::sync::mpsc::{Receiver, SendError, Sender, channel};

use crate::interfaces::Command;

#[derive(Debug)]
pub struct DefaultCommandPubSub<CommandBase: Command> {
    subject: Sender<CommandBase>,
}

impl<CommandBase: Command> DefaultCommandPubSub<CommandBase> {
    pub fn new(subject: Sender<CommandBase>) -> Self {
        Self { subject }
    }

    pub fn channel() -> (Self, Receiver<CommandBase>) {
        let (subject, receiver) = channel();
        (Self::new(subject), receiver)
    }

    pub fn publish<T>(&self, command: T) -> Result<(), SendError<CommandBase>>
    where
        T: Into<CommandBase>,
    {
        self.subject.send(command.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct KillDragonCommand(&'static str);

    #[test]
    fn publish_sends_command_to_subject() {
        let (pubsub, receiver) = DefaultCommandPubSub::<KillDragonCommand>::channel();

        pubsub
            .publish(KillDragonCommand("hero-1"))
            .expect("command should publish");

        assert_eq!(
            receiver.recv().expect("command should be received"),
            KillDragonCommand("hero-1")
        );
    }
}
