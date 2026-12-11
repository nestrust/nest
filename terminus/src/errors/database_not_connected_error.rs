use crate::errors::DATABASE_NOT_CONNECTED;
use thiserror::Error;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{message}")]
pub struct DatabaseNotConnectedError {
    pub message: String,
}

impl Default for DatabaseNotConnectedError {
    fn default() -> Self {
        Self {
            message: DATABASE_NOT_CONNECTED.to_string(),
        }
    }
}
