use std::any::Any;

pub trait IQueryResult: Any + Send + Sync {}

impl<T> IQueryResult for T where T: Any + Send + Sync {}

pub type QueryResult = Box<dyn IQueryResult>;
