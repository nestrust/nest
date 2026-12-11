//! Port map for upstream `lib/errors/cannot-determine-type.error.ts`.

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
#[error(
    "Cannot determine a type for the \"{hostClass}.{propertyKey}\" field (union/intersection/ambiguous type was used). Make sure your property is decorated with a \"@Prop({{ type: TYPE_HERE }})\" decorator."
)]
pub struct CannotDetermineTypeError {
    pub hostClass: String,
    pub propertyKey: String,
}

impl CannotDetermineTypeError {
    pub fn new(host_class: impl Into<String>, property_key: impl Into<String>) -> Self {
        Self {
            hostClass: host_class.into(),
            propertyKey: property_key.into(),
        }
    }
}
