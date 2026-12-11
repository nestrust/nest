use crate::common::decorators::core::exception_filters_decorator::DecoratorItem;

pub fn catch<T: 'static>() -> DecoratorItem {
    DecoratorItem::filter::<T>()
}
