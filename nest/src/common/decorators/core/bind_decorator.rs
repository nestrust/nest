use crate::common::decorators::core::apply_decorators::{
    CommonDecorator, DecoratorMetadata, DecoratorTarget,
};
use crate::common::decorators::http::route_params_decorator::{ParamData, RouteParamDecorator};
use crate::common::enums::RouteParamtypes;
use crate::common::utils::InvalidDecoratorItemException;
use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundParamDecorator {
    pub paramtype: RouteParamtypes,
    pub data: Option<ParamData>,
    pub pipes: Vec<InjectionToken>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bind {
    decorators: Vec<RouteParamDecorator>,
}

impl Bind {
    pub fn new(decorators: impl IntoIterator<Item = RouteParamDecorator>) -> Self {
        Self {
            decorators: decorators.into_iter().collect(),
        }
    }
}

impl CommonDecorator for Bind {
    fn apply(
        &self,
        target: &DecoratorTarget,
        metadata: &mut DecoratorMetadata,
    ) -> Result<(), InvalidDecoratorItemException> {
        if target.is_method() {
            for (index, decorator) in self.decorators.iter().enumerate() {
                metadata.bound_param_decorators.push(BoundParamDecorator {
                    paramtype: decorator.paramtype,
                    data: decorator.data.clone(),
                    pipes: decorator.pipes.clone(),
                });
                decorator.bind(metadata, index);
            }
        }

        Ok(())
    }
}
