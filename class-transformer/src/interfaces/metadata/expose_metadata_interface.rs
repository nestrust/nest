use crate::interfaces::ExposeOptions;

#[derive(Debug, Clone, PartialEq)]
pub struct ExposeMetadata {
    pub target: String,
    pub propertyName: Option<String>,
    pub options: ExposeOptions,
}
