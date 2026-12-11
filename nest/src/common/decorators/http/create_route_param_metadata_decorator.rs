use crate::common::decorators::core::apply_decorators::DecoratorMetadata;
use crate::common::decorators::http::route_params_decorator::{
    ParamData, RouteParamDecorator, RouteParamDecoratorMetadata,
};
use crate::core::metadata::InjectionToken;
use std::collections::BTreeMap;

pub fn assign_custom_parameter_metadata(
    args: &mut BTreeMap<String, RouteParamDecoratorMetadata>,
    factory: impl Into<String>,
    index: usize,
    data: Option<ParamData>,
    pipes: Vec<InjectionToken>,
) {
    let metadata = RouteParamDecoratorMetadata {
        index,
        paramtype: None,
        data,
        pipes,
        custom_factory: Some(factory.into()),
    };
    args.insert(metadata.key(), metadata);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateParamDecorator {
    factory: String,
    enhancers: Vec<RouteParamDecorator>,
}

impl CreateParamDecorator {
    pub fn new(factory: impl Into<String>) -> Self {
        Self {
            factory: factory.into(),
            enhancers: Vec::new(),
        }
    }

    pub fn with_enhancer(mut self, enhancer: RouteParamDecorator) -> Self {
        self.enhancers.push(enhancer);
        self
    }

    pub fn bind(
        &self,
        metadata: &mut DecoratorMetadata,
        index: usize,
        data: Option<ParamData>,
        pipes: Vec<InjectionToken>,
    ) {
        assign_custom_parameter_metadata(
            &mut metadata.route_args,
            self.factory.clone(),
            index,
            data,
            pipes,
        );
        for enhancer in &self.enhancers {
            enhancer.bind(metadata, index);
        }
    }
}
