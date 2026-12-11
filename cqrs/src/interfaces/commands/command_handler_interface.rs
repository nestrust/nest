use super::Command;

pub trait CommandHandler<C: Command, R>: Send + Sync {
    fn execute(&self, command: &C) -> R;
}

pub trait FallibleCommandHandler<C: Command, R>: Send + Sync {
    fn execute(&self, command: &C) -> Result<R, crate::exceptions::CqrsError>;
}

pub use CommandHandler as ICommandHandler;
