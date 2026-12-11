use class_validator::Validate;
use nest_common::pipes::{ValidationError, ValidationPipe};
use serde::{Serialize, de::DeserializeOwned};

pub fn with_class_validator<T>(pipe: ValidationPipe) -> ValidationPipe
where
    T: DeserializeOwned + Serialize + Validate + Send + Sync + 'static,
{
    pipe.withValidator::<T>(|dto, _| {
        dto.validate()
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|error| ValidationError {
                property: error.property,
                constraints: [(error.constraint, error.message)].into_iter().collect(),
                children: Vec::new(),
            })
            .collect()
    })
}
