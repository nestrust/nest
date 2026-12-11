use crate::common::decorators::core::apply_decorators::{
    CommonDecorator, DecoratorMetadata, DecoratorTarget,
};
use crate::common::utils::InvalidDecoratorItemException;
use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetadataValue {
    Bool(bool),
    Number(i64),
    Text(String),
    TextList(Vec<String>),
    Tokens(Vec<InjectionToken>),
}

impl From<bool> for MetadataValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i64> for MetadataValue {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<&str> for MetadataValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for MetadataValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetMetadata {
    pub key: String,
    pub value: MetadataValue,
}

impl SetMetadata {
    pub fn new(key: impl Into<String>, value: impl Into<MetadataValue>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

impl CommonDecorator for SetMetadata {
    fn apply(
        &self,
        _target: &DecoratorTarget,
        metadata: &mut DecoratorMetadata,
    ) -> Result<(), InvalidDecoratorItemException> {
        metadata.custom.insert(self.key.clone(), self.value.clone());
        Ok(())
    }
}
