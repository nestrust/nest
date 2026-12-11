use super::Command;

pub trait ICommandBus<C: Command, R>: Send + Sync {
    fn execute(&mut self, command: C) -> R;
}
