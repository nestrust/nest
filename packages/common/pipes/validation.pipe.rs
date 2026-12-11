use super::{
    ExceptionFactory,
    native_pipe::{NativePipe, TransformFuture, asHttpValue, native_pipe},
};
use crate::{
    HttpError, HttpValue, Instance, contracts::json_value::to_json,
    contracts::pipe::PipeArgumentMetadata,
};
use crate::{
    HttpStatus,
    utils::{httpErrorByCode, strip_proto_keys::stripProtoKeys},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    any::TypeId,
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidationError {
    pub property: String,
    pub constraints: BTreeMap<String, String>,
    pub children: Vec<Self>,
}
impl ValidationError {
    pub fn new(property: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            property: property.into(),
            constraints: BTreeMap::from([("validation".into(), message.into())]),
            children: Vec::new(),
        }
    }
}

#[derive(Clone, Default)]
pub struct ValidatorOptions {
    pub whitelist: bool,
    pub forbidNonWhitelisted: bool,
    pub forbidUnknownValues: bool,
    pub stopAtFirstError: bool,
}

#[derive(Clone)]
pub struct ValidationPipeOptions {
    pub transform: bool,
    pub disableErrorMessages: bool,
    pub validateCustomDecorators: bool,
    pub expectedType: Option<TypeId>,
    pub errorHttpStatusCode: HttpStatus,
    pub exceptionFactory: Option<ExceptionFactory<Vec<ValidationError>>>,
    pub maxErrorMessagesLength: Option<usize>,
    pub validatorOptions: ValidatorOptions,
}
impl Default for ValidationPipeOptions {
    fn default() -> Self {
        Self {
            transform: false,
            disableErrorMessages: false,
            validateCustomDecorators: false,
            expectedType: None,
            errorHttpStatusCode: HttpStatus::BAD_REQUEST,
            exceptionFactory: None,
            maxErrorMessagesLength: None,
            validatorOptions: ValidatorOptions::default(),
        }
    }
}

type DtoDecoder = Arc<
    dyn Fn(Value, &ValidatorOptions) -> Result<(Instance, Value), Vec<ValidationError>>
        + Send
        + Sync,
>;
#[derive(Clone, Default)]
pub struct ValidationPipe {
    options: ValidationPipeOptions,
    decoders: HashMap<TypeId, DtoDecoder>,
}
impl ValidationPipe {
    pub fn new(options: ValidationPipeOptions) -> Self {
        Self {
            options,
            ..Self::default()
        }
    }
    pub fn withDto<T: DeserializeOwned + Serialize + Send + Sync + 'static>(self) -> Self {
        self.withValidator::<T>(|_, _| Vec::new())
    }
    pub fn withValidatedDto<
        T: DeserializeOwned + Serialize + validator::Validate + Send + Sync + 'static,
    >(
        self,
    ) -> Self {
        self.withValidator::<T>(|dto, _| {
            dto.validate()
                .err()
                .map(validationErrors)
                .unwrap_or_default()
        })
    }
    pub fn withValidator<T>(
        mut self,
        validate: impl Fn(&T, &ValidatorOptions) -> Vec<ValidationError> + Send + Sync + 'static,
    ) -> Self
    where
        T: DeserializeOwned + Serialize + Send + Sync + 'static,
    {
        self.decoders.insert(
            TypeId::of::<T>(),
            Arc::new(move |input, opts| {
                let dto: T = serde_json::from_value(input.clone())
                    .map_err(|error| vec![ValidationError::new("", error.to_string())])?;
                let mut errors = validate(&dto, opts);
                let mut output = input;
                if opts.whitelist {
                    let serialized = serde_json::to_value(&dto)
                        .map_err(|error| vec![ValidationError::new("", error.to_string())])?;
                    filterProperties(
                        &mut output,
                        &serialized,
                        opts.forbidNonWhitelisted,
                        "",
                        &mut errors,
                    );
                }
                if !errors.is_empty() {
                    if opts.stopAtFirstError {
                        errors.truncate(1);
                    }
                    return Err(errors);
                }
                Ok((Arc::new(dto), output))
            }),
        );
        self
    }

    pub fn transform(
        &self,
        value: Instance,
        metadata: &PipeArgumentMetadata,
    ) -> Result<Instance, HttpError> {
        if metadata.r#type == "custom" && !self.options.validateCustomDecorators {
            return Ok(value);
        }
        let metatype = self.options.expectedType.or(metadata.metatype);
        let Some(decoder) = metatype.and_then(|id| self.decoders.get(&id)) else {
            if self.options.validatorOptions.forbidUnknownValues
                && metatype.is_some()
                && asHttpValue(&value).is_some_and(|value| matches!(value, HttpValue::Object(_)))
            {
                return Err(self.createExceptionFactory(vec![ValidationError::new(
                    "",
                    "an unknown value was passed to the validate function",
                )]));
            }
            return Ok(if self.options.transform {
                transformPrimitive(value, metadata, metatype)
            } else {
                value
            });
        };
        let input = asHttpValue(&value).ok_or_else(|| {
            self.createExceptionFactory(vec![ValidationError::new("", "Invalid value")])
        })?;
        let mut json = to_json(&input).map_err(HttpError::Unknown)?;
        stripProtoKeys(&mut json);
        let (dto, json) = decoder(json, &self.options.validatorOptions)
            .map_err(|errors| self.createExceptionFactory(errors))?;
        if self.options.transform {
            Ok(dto)
        } else {
            Ok(Arc::new(json))
        }
    }

    pub fn createExceptionFactory(&self, errors: Vec<ValidationError>) -> HttpError {
        if let Some(factory) = &self.options.exceptionFactory {
            return factory(errors);
        }
        if self.options.disableErrorMessages {
            return httpErrorByCode(self.options.errorHttpStatusCode, HttpValue::Null);
        }
        let messages = flattenValidationErrors(&errors, self.options.maxErrorMessagesLength);
        httpErrorByCode(self.options.errorHttpStatusCode, messages)
    }
}
impl NativePipe for ValidationPipe {
    fn run(self: Arc<Self>, value: Instance, metadata: PipeArgumentMetadata) -> TransformFuture {
        Box::pin(async move { self.transform(value, &metadata) })
    }
}
native_pipe!(ValidationPipe);

fn transformPrimitive(
    value: Instance,
    metadata: &PipeArgumentMetadata,
    metatype: Option<TypeId>,
) -> Instance {
    if !matches!(metadata.r#type, "param" | "query") || metadata.data.is_none() {
        return value;
    }
    let Some(HttpValue::String(text)) = asHttpValue(&value) else {
        return value;
    };
    if metatype == Some(TypeId::of::<bool>()) {
        Arc::new(HttpValue::Bool(text == "true"))
    } else if [TypeId::of::<f32>(), TypeId::of::<f64>()]
        .into_iter()
        .any(|number| Some(number) == metatype)
    {
        let text = text.trim();
        Arc::new(HttpValue::Number(if text.is_empty() {
            0.0
        } else {
            text.parse().unwrap_or(f64::NAN)
        }))
    } else {
        value
    }
}

fn flattenValidationErrors(errors: &[ValidationError], limit: Option<usize>) -> Vec<String> {
    let mut pending: Vec<_> = errors
        .iter()
        .rev()
        .map(|error| (String::new(), error))
        .collect();
    let mut messages = Vec::new();
    let mut remaining = super::validation_errors_constants::resolveMaxErrorMessagesLength(limit);
    while let Some((parent, error)) = pending.pop() {
        let path = if parent.is_empty() {
            error.property.clone()
        } else {
            format!("{parent}.{}", error.property)
        };
        pending.extend(
            error
                .children
                .iter()
                .rev()
                .map(|child| (path.clone(), child)),
        );
        for message in error.constraints.values() {
            if remaining == 0 {
                messages.push(super::validation_errors_constants::OMITTED_ERRORS_MESSAGE.into());
                return messages;
            }
            let message = if parent.is_empty() {
                message.clone()
            } else {
                format!("{parent}.{message}")
            };
            remaining = remaining.saturating_sub(message.encode_utf16().count());
            messages.push(message);
        }
    }
    messages
}

fn filterProperties(
    input: &mut Value,
    model: &Value,
    forbid: bool,
    parent: &str,
    errors: &mut Vec<ValidationError>,
) {
    match (input, model) {
        (Value::Object(input), Value::Object(model)) => {
            input.retain(|key, value| {
                let path = if parent.is_empty() {
                    key.clone()
                } else {
                    format!("{parent}.{key}")
                };
                if let Some(known) = model.get(key) {
                    filterProperties(value, known, forbid, &path, errors);
                    true
                } else {
                    if forbid {
                        errors.push(ValidationError::new(
                            &path,
                            format!("property {path} should not exist"),
                        ));
                    }
                    false
                }
            });
        }
        (Value::Array(input), Value::Array(model)) => {
            for (index, (value, known)) in input.iter_mut().zip(model).enumerate() {
                filterProperties(value, known, forbid, &format!("{parent}.{index}"), errors);
            }
        }
        _ => {}
    }
}

fn validationErrors(errors: validator::ValidationErrors) -> Vec<ValidationError> {
    use validator::ValidationErrorsKind;
    errors
        .into_errors()
        .into_iter()
        .map(|(property, error)| match error {
            ValidationErrorsKind::Field(errors) => ValidationError {
                property: property.to_string(),
                constraints: errors
                    .into_iter()
                    .map(|error| {
                        let code = error.code.into_owned();
                        let message = error
                            .message
                            .map(|message| message.into_owned())
                            .unwrap_or_else(|| format!("{property}: {code}"));
                        (code, message)
                    })
                    .collect(),
                children: Vec::new(),
            },
            ValidationErrorsKind::Struct(errors) => ValidationError {
                property: property.into_owned(),
                children: validationErrors(*errors),
                ..Default::default()
            },
            ValidationErrorsKind::List(errors) => ValidationError {
                property: property.into_owned(),
                children: errors
                    .into_iter()
                    .map(|(index, errors)| ValidationError {
                        property: index.to_string(),
                        children: validationErrors(*errors),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
        })
        .collect()
}
