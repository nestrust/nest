use crate::{DynamicModule, ForwardReference};
pub fn forwardRef(factory: impl Fn() -> DynamicModule + Send + Sync + 'static) -> DynamicModule {
    DynamicModule::Forward(ForwardReference::new(move || Ok(factory())))
}
