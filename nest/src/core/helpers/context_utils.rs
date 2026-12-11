//! Source: nestjs-upstream/packages/core/helpers/context-utils.ts.

use crate::core::helpers::{ClassMetadata, ContextType, ExecutionContextHost};
use crate::core::metadata::HandlerId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamProperties {
    pub index: usize,
    pub param_type: String,
    pub data: Option<String>,
    pub pipes: Vec<String>,
    pub metatype: Option<String>,
}

impl ParamProperties {
    pub fn new(index: usize, param_type: impl Into<String>) -> Self {
        Self {
            index,
            param_type: param_type.into(),
            data: None,
            pipes: Vec::new(),
            metatype: None,
        }
    }

    pub fn with_data(mut self, data: impl Into<String>) -> Self {
        self.data = Some(data.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContextUtils;

impl ContextUtils {
    pub fn map_param_type(key: &str) -> &str {
        key.split_once(':')
            .map_or(key, |(param_type, _)| param_type)
    }

    pub fn get_arguments_length(metadata: &[ParamProperties]) -> usize {
        metadata
            .iter()
            .map(|param| param.index)
            .max()
            .map_or(0, |index| index + 1)
    }

    pub fn create_null_array<T>(length: usize) -> Vec<Option<T>> {
        std::iter::repeat_with(|| None).take(length).collect()
    }

    pub fn merge_params_metatypes(
        params_properties: &[ParamProperties],
        paramtypes: Option<&[impl AsRef<str>]>,
    ) -> Vec<ParamProperties> {
        let Some(paramtypes) = paramtypes else {
            return params_properties.to_vec();
        };

        params_properties
            .iter()
            .cloned()
            .map(|mut param| {
                param.metatype = paramtypes
                    .get(param.index)
                    .map(|metatype| metatype.as_ref().to_owned());
                param
            })
            .collect()
    }

    pub fn get_custom_factory<'a, R>(
        factory: Option<impl for<'data> Fn(&'data str, ExecutionContextHost) -> R + 'a>,
        data: &'a str,
        context_type: ContextType,
    ) -> Box<dyn Fn(Vec<String>) -> Option<R> + 'a> {
        match factory {
            Some(factory) => Box::new(move |args| {
                let mut context = ExecutionContextHost::new(args);
                context.set_context_type(context_type);
                Some(factory(data, context))
            }),
            None => Box::new(|_| None),
        }
    }

    pub fn get_context_factory(
        context_type: ContextType,
        instance: Option<&ClassMetadata>,
        callback: Option<&HandlerId>,
    ) -> impl Fn(Vec<String>) -> ExecutionContextHost {
        let class_name = instance.map(|metadata| metadata.name().to_owned());
        let handler = callback.map(|handler| handler.as_str().to_owned());
        move |args| {
            let mut context = ExecutionContextHost::new(args);
            context.set_context_type(context_type);
            if let Some(class_name) = class_name.clone() {
                context.set_class_name(class_name);
            }
            if let Some(handler) = handler.clone() {
                context.set_handler(handler);
            }
            context
        }
    }
}
