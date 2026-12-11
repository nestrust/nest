#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryHandlerMetadata {
    pub query_id: String,
    pub handler_name: String,
}

pub fn query_handler(
    query_id: impl Into<String>,
    handler_name: impl Into<String>,
) -> QueryHandlerMetadata {
    QueryHandlerMetadata {
        query_id: query_id.into(),
        handler_name: handler_name.into(),
    }
}
