use std::any::Any;

pub trait Command: Any + Send + Sync {}

impl<T> Command for T where T: Any + Send + Sync {}

pub use Command as ICommand;
