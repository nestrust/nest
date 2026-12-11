use crate::common::decorators::core::exception_filters_decorator::{
    DecoratorCapabilities, DecoratorItem, EnhancerDecoratorKind, UseEnhancers,
};
use crate::core::metadata::InjectionToken;

impl DecoratorItem {
    pub fn pipe<T: 'static>() -> Self {
        Self {
            token: InjectionToken::of::<T>(),
            capabilities: DecoratorCapabilities {
                transform: true,
                ..DecoratorCapabilities::default()
            },
        }
    }
}

impl UseEnhancers {
    pub fn pipes(items: impl IntoIterator<Item = DecoratorItem>) -> Self {
        Self::new(EnhancerDecoratorKind::Pipe, items)
    }
}

pub fn use_pipes(items: impl IntoIterator<Item = DecoratorItem>) -> UseEnhancers {
    UseEnhancers::pipes(items)
}
