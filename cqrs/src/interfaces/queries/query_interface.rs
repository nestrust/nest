use std::any::Any;

pub trait Query: Any + Send + Sync {}

impl<T> Query for T where T: Any + Send + Sync {}

pub use Query as IQuery;
