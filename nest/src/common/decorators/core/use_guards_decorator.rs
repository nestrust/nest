use crate::common::decorators::core::exception_filters_decorator::{
    DecoratorCapabilities, DecoratorItem, EnhancerDecoratorKind, UseEnhancers,
};
use crate::core::metadata::InjectionToken;

impl DecoratorItem {
    pub fn guard<T: 'static>() -> Self {
        Self {
            token: InjectionToken::of::<T>(),
            capabilities: DecoratorCapabilities {
                can_activate: true,
                ..DecoratorCapabilities::default()
            },
        }
    }
}

impl UseEnhancers {
    pub fn guards(items: impl IntoIterator<Item = DecoratorItem>) -> Self {
        Self::new(EnhancerDecoratorKind::Guard, items)
    }
}

pub fn use_guards(items: impl IntoIterator<Item = DecoratorItem>) -> UseEnhancers {
    UseEnhancers::guards(items)
}
