pub mod circular_dependency_exception;

pub use circular_dependency_exception::CircularDependencyException;

#[derive(Debug, thiserror::Error)]
pub enum SequelizeError {
    #[error(transparent)]
    CircularDependency(#[from] CircularDependencyException),
    #[error("SeaORM connection error: {0}")]
    Connection(#[from] sea_orm::DbErr),
    #[error("{0}")]
    Message(String),
}

pub type SequelizeResult<T> = Result<T, SequelizeError>;
