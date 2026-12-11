use super::Query;

pub trait QueryHandler<Q: Query, R>: Send + Sync {
    fn execute(&self, query: &Q) -> R;
}

pub use QueryHandler as IQueryHandler;
