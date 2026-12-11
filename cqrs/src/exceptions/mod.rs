pub mod command_not_found_exception;
pub mod invalid_command_handler_exception;
pub mod invalid_events_handler_exception;
pub mod invalid_query_handler_exception;
pub mod invalid_saga_exception;
pub mod query_not_found_exception;
pub mod unsupported_saga_scope_exception;

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};

pub use command_not_found_exception::CommandHandlerNotFoundException;
pub use invalid_command_handler_exception::InvalidCommandHandlerException;
pub use invalid_events_handler_exception::InvalidEventsHandlerException;
pub use invalid_query_handler_exception::InvalidQueryHandlerException;
pub use invalid_saga_exception::InvalidSagaException;
pub use query_not_found_exception::QueryHandlerNotFoundException;
pub use unsupported_saga_scope_exception::UnsupportedSagaScopeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CqrsError {
    CommandHandlerNotFound { command_name: String },
    QueryHandlerNotFound { query_name: String },
    InvalidCommandHandler,
    InvalidQueryHandler,
    InvalidEventsHandler,
    InvalidSaga,
    UnsupportedSagaScope,
    HandlerResultTypeMismatch { expected: &'static str },
}

impl Display for CqrsError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::CommandHandlerNotFound { command_name } => {
                write!(f, "Command handler for {command_name} was not found")
            }
            Self::QueryHandlerNotFound { query_name } => {
                write!(f, "Query handler for {query_name} was not found")
            }
            Self::InvalidCommandHandler => write!(f, "Invalid command handler"),
            Self::InvalidQueryHandler => write!(f, "Invalid query handler"),
            Self::InvalidEventsHandler => write!(f, "Invalid events handler"),
            Self::InvalidSaga => write!(f, "Invalid saga"),
            Self::UnsupportedSagaScope => write!(f, "Unsupported saga scope"),
            Self::HandlerResultTypeMismatch { expected } => {
                write!(f, "Handler result type mismatch; expected {expected}")
            }
        }
    }
}

impl Error for CqrsError {}
