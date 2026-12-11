#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandHandlerMetadata {
    pub command_id: String,
    pub handler_name: String,
}

pub fn command_handler(
    command_id: impl Into<String>,
    handler_name: impl Into<String>,
) -> CommandHandlerMetadata {
    CommandHandlerMetadata {
        command_id: command_id.into(),
        handler_name: handler_name.into(),
    }
}
