use super::Query;

pub trait IQueryBus<Q: Query, R>: Send + Sync {
    fn execute(&mut self, query: Q) -> R;
}
