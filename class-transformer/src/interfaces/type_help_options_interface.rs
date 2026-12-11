use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct TypeHelpOptions {
    pub newObject: Value,
    pub object: Value,
    pub property: Option<String>,
}
