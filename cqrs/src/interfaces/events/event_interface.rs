use std::any::Any;

pub trait Event: Any + Send + Sync {}

impl<T> Event for T where T: Any + Send + Sync {}

pub use Event as IEvent;
