use crate::common::constants::PARAMTYPES_METADATA;
use crate::common::decorators::core::apply_decorators::{
    CommonDecorator, DecoratorMetadata, DecoratorTarget,
};
use crate::common::decorators::core::set_metadata_decorator::MetadataValue;
use crate::common::utils::InvalidDecoratorItemException;
use crate::core::metadata::InjectionToken;

/// Nested dependency input used by upstream `Dependencies(...deps)` flattening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyInput {
    Token(InjectionToken),
    Nested(Vec<DependencyInput>),
}

impl DependencyInput {
    pub fn flatten_into(self, output: &mut Vec<InjectionToken>) {
        match self {
            Self::Token(token) => output.push(token),
            Self::Nested(items) => {
                for item in items {
                    item.flatten_into(output);
                }
            }
        }
    }
}

impl From<InjectionToken> for DependencyInput {
    fn from(value: InjectionToken) -> Self {
        Self::Token(value)
    }
}

impl From<Vec<DependencyInput>> for DependencyInput {
    fn from(value: Vec<DependencyInput>) -> Self {
        Self::Nested(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependencies {
    dependencies: Vec<InjectionToken>,
}

impl Dependencies {
    pub fn new(dependencies: impl IntoIterator<Item = InjectionToken>) -> Self {
        Self {
            dependencies: dependencies.into_iter().collect(),
        }
    }

    pub fn from_nested(dependencies: impl IntoIterator<Item = DependencyInput>) -> Self {
        let mut flattened = Vec::new();
        for dependency in dependencies {
            dependency.flatten_into(&mut flattened);
        }
        Self {
            dependencies: flattened,
        }
    }

    pub fn dependencies(&self) -> &[InjectionToken] {
        &self.dependencies
    }
}

impl CommonDecorator for Dependencies {
    fn apply(
        &self,
        _target: &DecoratorTarget,
        metadata: &mut DecoratorMetadata,
    ) -> Result<(), InvalidDecoratorItemException> {
        metadata.custom.insert(
            PARAMTYPES_METADATA.to_owned(),
            MetadataValue::Tokens(self.dependencies.clone()),
        );
        Ok(())
    }
}
