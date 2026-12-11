use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;

use crate::AsyncContext;
use crate::exceptions::CqrsError;
use crate::interfaces::{Query, QueryHandler};

type ErasedQueryHandler =
    Box<dyn Fn(&dyn Any) -> Result<Box<dyn Any + Send + Sync>, CqrsError> + Send + Sync>;

pub type QueryHandlerType<Q, R> = Box<dyn QueryHandler<Q, R>>;

pub struct QueryBus {
    handlers: HashMap<TypeId, ErasedQueryHandler>,
    published: Vec<TypeId>,
}

impl QueryBus {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            published: Vec::new(),
        }
    }

    pub fn bind<Q, R, H>(&mut self, handler: H)
    where
        Q: Query,
        R: Any + Send + Sync,
        H: QueryHandler<Q, R> + 'static,
    {
        self.handlers.insert(
            TypeId::of::<Q>(),
            Box::new(move |query| {
                let query = query
                    .downcast_ref::<Q>()
                    .ok_or(CqrsError::InvalidQueryHandler)?;
                Ok(Box::new(handler.execute(query)))
            }),
        );
    }

    pub fn execute<Q, R>(&mut self, query: Q) -> Result<R, CqrsError>
    where
        Q: Query,
        R: Any + Send + Sync,
    {
        self.execute_ref(&query)
    }

    pub fn execute_with_context<Q, R>(
        &mut self,
        query: Q,
        async_context: &AsyncContext,
    ) -> Result<R, CqrsError>
    where
        Q: Query,
        R: Any + Send + Sync,
    {
        async_context.attach_to(&query);
        self.execute_ref(&query)
    }

    fn execute_ref<Q, R>(&mut self, query: &Q) -> Result<R, CqrsError>
    where
        Q: Query,
        R: Any + Send + Sync,
    {
        let query_id = TypeId::of::<Q>();
        let handler =
            self.handlers
                .get(&query_id)
                .ok_or_else(|| CqrsError::QueryHandlerNotFound {
                    query_name: type_name::<Q>().to_string(),
                })?;

        self.published.push(query_id);
        let result = handler(query)?;
        result.downcast::<R>().map(|value| *value).map_err(|_| {
            CqrsError::HandlerResultTypeMismatch {
                expected: type_name::<R>(),
            }
        })
    }

    pub fn published(&self) -> &[TypeId] {
        &self.published
    }
}

impl Default for QueryBus {
    fn default() -> Self {
        Self::new()
    }
}
