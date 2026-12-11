//! Port of upstream `lib/mapped-type.interface.ts`.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MappedField {
    pub property_name: String,
    pub design_type: Option<String>,
    pub initializer: Option<Value>,
}

impl MappedField {
    pub fn new(property_name: impl Into<String>) -> Self {
        Self {
            property_name: property_name.into(),
            design_type: None,
            initializer: None,
        }
    }

    pub fn with_design_type(mut self, design_type: impl Into<String>) -> Self {
        self.design_type = Some(design_type.into());
        self
    }

    pub fn with_initializer(mut self, initializer: impl Into<Value>) -> Self {
        self.initializer = Some(initializer.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationRule {
    IsString,
    MinLength(usize),
    IsOptional,
    ValidateIfDefined,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationMetadata {
    pub target: String,
    pub property_name: String,
    pub rule: ValidationRule,
}

impl ValidationMetadata {
    pub fn new(
        target: impl Into<String>,
        property_name: impl Into<String>,
        rule: ValidationRule,
    ) -> Self {
        Self {
            target: target.into(),
            property_name: property_name.into(),
            rule,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransformationKind {
    Expose,
    Type(String),
    TransformSuffix(String),
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransformationMetadata {
    pub target: String,
    pub property_name: String,
    pub kind: TransformationKind,
}

impl TransformationMetadata {
    pub fn new(
        target: impl Into<String>,
        property_name: impl Into<String>,
        kind: TransformationKind,
    ) -> Self {
        Self {
            target: target.into(),
            property_name: property_name.into(),
            kind,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationError {
    pub property_name: String,
    pub constraints: IndexMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MappedType {
    pub name: String,
    pub fields: IndexMap<String, MappedField>,
    pub validation_metadata: Vec<ValidationMetadata>,
    pub transformation_metadata: Vec<TransformationMetadata>,
}

impl MappedType {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            fields: IndexMap::new(),
            validation_metadata: Vec::new(),
            transformation_metadata: Vec::new(),
        }
    }

    pub fn with_field(mut self, field: MappedField) -> Self {
        self.fields.insert(field.property_name.clone(), field);
        self
    }

    pub fn with_validation(
        mut self,
        property_name: impl Into<String>,
        rule: ValidationRule,
    ) -> Self {
        self.validation_metadata.push(ValidationMetadata::new(
            self.name.clone(),
            property_name,
            rule,
        ));
        self
    }

    pub fn with_transformation(
        mut self,
        property_name: impl Into<String>,
        kind: TransformationKind,
    ) -> Self {
        self.transformation_metadata
            .push(TransformationMetadata::new(
                self.name.clone(),
                property_name,
                kind,
            ));
        self
    }

    pub fn default_instance(&self) -> Map<String, Value> {
        self.fields
            .values()
            .filter_map(|field| {
                field
                    .initializer
                    .as_ref()
                    .map(|value| (field.property_name.clone(), value.clone()))
            })
            .collect()
    }

    pub fn instance_to_instance(&self, source: &Map<String, Value>) -> Map<String, Value> {
        let mut target = source.clone();
        for metadata in &self.transformation_metadata {
            if let Some(Value::String(value)) = target.get_mut(&metadata.property_name) {
                if let TransformationKind::TransformSuffix(suffix) = &metadata.kind {
                    value.push_str(suffix);
                }
            }
        }
        target
    }

    pub fn validate(&self, instance: &Map<String, Value>) -> Vec<ValidationError> {
        let mut errors = Vec::new();
        for metadata in &self.validation_metadata {
            if matches!(
                metadata.rule,
                ValidationRule::IsOptional | ValidationRule::ValidateIfDefined
            ) {
                continue;
            }

            let value = instance.get(&metadata.property_name);
            if self.should_skip_validation(&metadata.property_name, value) {
                continue;
            }

            let message = match (&metadata.rule, value) {
                (ValidationRule::IsString, Some(Value::String(_))) => None,
                (ValidationRule::IsString, _) => Some((
                    "isString".to_owned(),
                    format!("{} must be a string", metadata.property_name),
                )),
                (ValidationRule::MinLength(min), Some(Value::String(value)))
                    if value.len() >= *min =>
                {
                    None
                }
                (ValidationRule::MinLength(min), _) => Some((
                    "minLength".to_owned(),
                    format!(
                        "{} must be longer than or equal to {} characters",
                        metadata.property_name, min
                    ),
                )),
                (ValidationRule::Custom(name), _) => Some((name.clone(), name.clone())),
                _ => None,
            };

            if let Some((key, message)) = message {
                let mut constraints = IndexMap::new();
                constraints.insert(key, message);
                errors.push(ValidationError {
                    property_name: metadata.property_name.clone(),
                    constraints,
                });
            }
        }
        errors
    }

    fn should_skip_validation(&self, property_name: &str, value: Option<&Value>) -> bool {
        self.validation_metadata.iter().any(|metadata| {
            metadata.property_name == property_name
                && match metadata.rule {
                    ValidationRule::IsOptional => {
                        value.is_none() || matches!(value, Some(Value::Null))
                    }
                    ValidationRule::ValidateIfDefined => value.is_none(),
                    _ => false,
                }
        })
    }
}
