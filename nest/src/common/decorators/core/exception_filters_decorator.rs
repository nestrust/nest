use crate::common::decorators::core::apply_decorators::{
    CommonDecorator, DecoratorMetadata, DecoratorTarget,
};
use crate::common::utils::{InvalidDecoratorItemException, validate_each};
use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecoratorCapabilities {
    pub can_activate: bool,
    pub intercept: bool,
    pub transform: bool,
    pub catch: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecoratorItem {
    pub token: InjectionToken,
    pub capabilities: DecoratorCapabilities,
}

impl DecoratorItem {
    pub fn filter<T: 'static>() -> Self {
        Self {
            token: InjectionToken::of::<T>(),
            capabilities: DecoratorCapabilities {
                catch: true,
                ..DecoratorCapabilities::default()
            },
        }
    }

    pub fn function<T: 'static>() -> Self {
        Self {
            token: InjectionToken::of::<T>(),
            capabilities: DecoratorCapabilities::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnhancerDecoratorKind {
    Guard,
    Interceptor,
    Pipe,
    Filter,
}

impl EnhancerDecoratorKind {
    pub const fn metadata_key(self) -> &'static str {
        match self {
            Self::Guard => crate::common::constants::GUARDS_METADATA,
            Self::Interceptor => crate::common::constants::INTERCEPTORS_METADATA,
            Self::Pipe => crate::common::constants::PIPES_METADATA,
            Self::Filter => crate::common::constants::EXCEPTION_FILTERS_METADATA,
        }
    }

    const fn decorator_name(self) -> &'static str {
        match self {
            Self::Guard => "@UseGuards",
            Self::Interceptor => "@UseInterceptors",
            Self::Pipe => "@UsePipes",
            Self::Filter => "@UseFilters",
        }
    }

    const fn item_name(self) -> &'static str {
        match self {
            Self::Guard => "guard",
            Self::Interceptor => "interceptor",
            Self::Pipe => "pipe",
            Self::Filter => "filter",
        }
    }

    fn is_valid(self, item: &DecoratorItem) -> bool {
        match self {
            Self::Guard => item.capabilities.can_activate,
            Self::Interceptor => item.capabilities.intercept,
            Self::Pipe => item.capabilities.transform,
            Self::Filter => item.capabilities.catch,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseEnhancers {
    kind: EnhancerDecoratorKind,
    items: Vec<DecoratorItem>,
}

impl UseEnhancers {
    pub fn filters(items: impl IntoIterator<Item = DecoratorItem>) -> Self {
        Self::new(EnhancerDecoratorKind::Filter, items)
    }

    pub(super) fn new(
        kind: EnhancerDecoratorKind,
        items: impl IntoIterator<Item = DecoratorItem>,
    ) -> Self {
        Self {
            kind,
            items: items.into_iter().collect(),
        }
    }
}

impl CommonDecorator for UseEnhancers {
    fn apply(
        &self,
        target: &DecoratorTarget,
        metadata: &mut DecoratorMetadata,
    ) -> Result<(), InvalidDecoratorItemException> {
        validate_each(
            Some(target.context_name()),
            &self.items,
            |item| self.kind.is_valid(item),
            self.kind.decorator_name(),
            self.kind.item_name(),
        )?;
        metadata.extend_enhancers(self.kind.metadata_key(), &self.items);
        Ok(())
    }
}

pub fn use_filters(items: impl IntoIterator<Item = DecoratorItem>) -> UseEnhancers {
    UseEnhancers::filters(items)
}
