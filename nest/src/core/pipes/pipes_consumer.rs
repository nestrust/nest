//! Source: nestjs-upstream/packages/core/pipes/pipes-consumer.ts.

use crate::common::enums::RouteParamtypes;
use crate::core::pipes::ParamsTokenFactory;

pub trait PipeTransform<Input> {
    type Output;

    fn transform(&self, value: Input) -> Self::Output;
}

pub trait StringPipeTransform {
    fn transform(&self, value: String) -> String;

    fn transform_with_metadata(&self, value: String, _metadata: &PipeTransformMetadata) -> String {
        self.transform(value)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PipesConsumer;

impl PipesConsumer {
    pub fn apply(&self, value: impl Into<String>, pipes: &[&dyn StringPipeTransform]) -> String {
        pipes
            .iter()
            .fold(value.into(), |current, pipe| pipe.transform(current))
    }

    pub fn apply_with_metadata(
        &self,
        value: impl Into<String>,
        metadata: PipeArgumentMetadata,
        pipes: &[&dyn StringPipeTransform],
    ) -> String {
        let token = ParamsTokenFactory.exchange_enum_for_string(metadata.param_type);
        self.apply_pipes(
            value,
            PipeTransformMetadata {
                metatype: metadata.metatype,
                param_type: token.to_owned(),
                data: metadata.data,
            },
            pipes,
        )
    }

    pub fn apply_pipes(
        &self,
        value: impl Into<String>,
        metadata: PipeTransformMetadata,
        transforms: &[&dyn StringPipeTransform],
    ) -> String {
        transforms.iter().fold(value.into(), |current, pipe| {
            pipe.transform_with_metadata(current, &metadata)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeArgumentMetadata {
    pub metatype: Option<String>,
    pub param_type: RouteParamtypes,
    pub data: Option<String>,
}

impl PipeArgumentMetadata {
    pub fn new(param_type: RouteParamtypes) -> Self {
        Self {
            metatype: None,
            param_type,
            data: None,
        }
    }

    pub fn with_metatype(mut self, metatype: impl Into<String>) -> Self {
        self.metatype = Some(metatype.into());
        self
    }

    pub fn with_data(mut self, data: impl Into<String>) -> Self {
        self.data = Some(data.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeTransformMetadata {
    pub metatype: Option<String>,
    pub param_type: String,
    pub data: Option<String>,
}
