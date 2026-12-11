use crate::adapters::HttpValue;
#[derive(Clone, Debug, PartialEq)]
pub struct HttpEntrypointMetadata {
    pub path: String,
    pub requestMethod: String,
    pub methodVersion: Option<Vec<Option<String>>>,
    pub controllerVersion: Option<Vec<Option<String>>>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct MiddlewareEntrypointMetadata {
    pub path: String,
    pub requestMethod: String,
    pub version: Option<Vec<Option<String>>>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Entrypoint<T = HttpValue> {
    pub id: Option<String>,
    pub kind: String,
    pub methodName: String,
    pub className: String,
    pub classNodeId: String,
    pub key: String,
    pub metadata: T,
}
