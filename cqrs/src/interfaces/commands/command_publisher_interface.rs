use super::Command;

pub trait ICommandPublisher<CommandBase: Command>: Send + Sync {
    type Output;

    fn publish(&mut self, command: CommandBase) -> Self::Output;
}
