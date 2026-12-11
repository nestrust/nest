use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;

use crate::AsyncContext;
use crate::exceptions::CqrsError;
use crate::interfaces::{Command, CommandHandler, FallibleCommandHandler};

type ErasedCommandHandler =
    Box<dyn Fn(&dyn Any) -> Result<Box<dyn Any + Send + Sync>, CqrsError> + Send + Sync>;

pub type CommandHandlerType<C, R> = Box<dyn CommandHandler<C, R>>;

pub struct CommandBus {
    handlers: HashMap<TypeId, ErasedCommandHandler>,
    published: Vec<TypeId>,
}

impl CommandBus {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            published: Vec::new(),
        }
    }

    pub fn bind<C, R, H>(&mut self, handler: H)
    where
        C: Command,
        R: Any + Send + Sync,
        H: CommandHandler<C, R> + 'static,
    {
        self.handlers.insert(
            TypeId::of::<C>(),
            Box::new(move |command| {
                let command = command
                    .downcast_ref::<C>()
                    .ok_or(CqrsError::InvalidCommandHandler)?;
                Ok(Box::new(handler.execute(command)))
            }),
        );
    }

    pub fn bind_fallible<C, R, H>(&mut self, handler: H)
    where
        C: Command,
        R: Any + Send + Sync,
        H: FallibleCommandHandler<C, R> + 'static,
    {
        self.handlers.insert(
            TypeId::of::<C>(),
            Box::new(move |command| {
                let command = command
                    .downcast_ref::<C>()
                    .ok_or(CqrsError::InvalidCommandHandler)?;
                Ok(Box::new(handler.execute(command)?))
            }),
        );
    }

    pub fn execute<C, R>(&mut self, command: C) -> Result<R, CqrsError>
    where
        C: Command,
        R: Any + Send + Sync,
    {
        self.execute_ref(&command)
    }

    pub fn execute_with_context<C, R>(
        &mut self,
        command: C,
        async_context: &AsyncContext,
    ) -> Result<R, CqrsError>
    where
        C: Command,
        R: Any + Send + Sync,
    {
        async_context.attach_to(&command);
        self.execute_ref(&command)
    }

    fn execute_ref<C, R>(&mut self, command: &C) -> Result<R, CqrsError>
    where
        C: Command,
        R: Any + Send + Sync,
    {
        let command_id = TypeId::of::<C>();
        let handler =
            self.handlers
                .get(&command_id)
                .ok_or_else(|| CqrsError::CommandHandlerNotFound {
                    command_name: type_name::<C>().to_string(),
                })?;

        self.published.push(command_id);
        let result = handler(command)?;
        result.downcast::<R>().map(|value| *value).map_err(|_| {
            CqrsError::HandlerResultTypeMismatch {
                expected: type_name::<R>(),
            }
        })
    }

    pub fn published(&self) -> &[TypeId] {
        &self.published
    }
}

impl Default for CommandBus {
    fn default() -> Self {
        Self::new()
    }
}
