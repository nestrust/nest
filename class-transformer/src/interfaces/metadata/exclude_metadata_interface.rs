use crate::interfaces::ExcludeOptions;

#[derive(Debug, Clone, PartialEq)]
pub struct ExcludeMetadata {
    pub target: String,
    pub propertyName: Option<String>,
    pub options: ExcludeOptions,
}
