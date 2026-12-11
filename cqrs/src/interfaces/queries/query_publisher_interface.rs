use super::Query;

pub trait IQueryPublisher<QueryBase: Query>: Send + Sync {
    type Output;

    fn publish(&mut self, query: QueryBase) -> Self::Output;
}
