#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SagaMetadata {
    pub method_name: String,
}

pub fn saga(method_name: impl Into<String>) -> SagaMetadata {
    SagaMetadata {
        method_name: method_name.into(),
    }
}
