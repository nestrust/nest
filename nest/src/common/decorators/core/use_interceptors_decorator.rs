use crate::common::decorators::core::exception_filters_decorator::{
    DecoratorCapabilities, DecoratorItem, EnhancerDecoratorKind, UseEnhancers,
};
use crate::core::metadata::InjectionToken;

impl DecoratorItem {
    pub fn interceptor<T: 'static>() -> Self {
        Self {
            token: InjectionToken::of::<T>(),
            capabilities: DecoratorCapabilities {
                intercept: true,
                ..DecoratorCapabilities::default()
            },
        }
    }
}

impl UseEnhancers {
    pub fn interceptors(items: impl IntoIterator<Item = DecoratorItem>) -> Self {
        Self::new(EnhancerDecoratorKind::Interceptor, items)
    }
}

pub fn use_interceptors(items: impl IntoIterator<Item = DecoratorItem>) -> UseEnhancers {
    UseEnhancers::interceptors(items)
}
