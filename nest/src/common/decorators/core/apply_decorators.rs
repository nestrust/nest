use crate::common::decorators::core::bind_decorator::BoundParamDecorator;
use crate::common::decorators::core::exception_filters_decorator::DecoratorItem;
use crate::common::decorators::core::set_metadata_decorator::MetadataValue;
use crate::common::decorators::http::route_params_decorator::RouteParamDecoratorMetadata;
use crate::common::utils::InvalidDecoratorItemException;
use crate::core::metadata::{HandlerId, InjectionToken};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DecoratorTarget {
    Class(InjectionToken),
    Method(HandlerId),
}

impl DecoratorTarget {
    pub fn class<T: 'static>() -> Self {
        Self::Class(InjectionToken::of::<T>())
    }

    pub fn method<T: 'static>(method: impl AsRef<str>) -> Self {
        Self::Method(HandlerId::for_type::<T>(method))
    }

    pub(super) fn context_name(&self) -> &str {
        match self {
            Self::Class(token) => token.label(),
            Self::Method(handler) => handler.as_str(),
        }
    }

    pub(super) fn is_method(&self) -> bool {
        matches!(self, Self::Method(_))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecoratorMetadata {
    pub(super) custom: BTreeMap<String, MetadataValue>,
    pub(super) enhancers: BTreeMap<&'static str, Vec<DecoratorItem>>,
    pub(crate) route_args: BTreeMap<String, RouteParamDecoratorMetadata>,
    pub(crate) response_passthrough: bool,
    pub(super) bound_param_decorators: Vec<BoundParamDecorator>,
}

impl DecoratorMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn custom(&self, key: &str) -> Option<&MetadataValue> {
        self.custom.get(key)
    }

    pub fn enhancer_items(&self, key: &'static str) -> &[DecoratorItem] {
        self.enhancers.get(key).map_or(&[], Vec::as_slice)
    }

    pub fn route_args(&self) -> &BTreeMap<String, RouteParamDecoratorMetadata> {
        &self.route_args
    }

    pub fn response_passthrough(&self) -> bool {
        self.response_passthrough
    }

    pub fn bound_param_decorators(&self) -> &[BoundParamDecorator] {
        &self.bound_param_decorators
    }

    pub(super) fn extend_enhancers(&mut self, key: &'static str, items: &[DecoratorItem]) {
        self.enhancers
            .entry(key)
            .or_default()
            .extend(items.iter().cloned());
    }
}

pub trait CommonDecorator {
    fn apply(
        &self,
        target: &DecoratorTarget,
        metadata: &mut DecoratorMetadata,
    ) -> Result<(), InvalidDecoratorItemException>;
}

pub fn apply_decorators(
    target: &DecoratorTarget,
    metadata: &mut DecoratorMetadata,
    decorators: &[&dyn CommonDecorator],
) -> Result<(), InvalidDecoratorItemException> {
    for decorator in decorators {
        decorator.apply(target, metadata)?;
    }

    Ok(())
}
