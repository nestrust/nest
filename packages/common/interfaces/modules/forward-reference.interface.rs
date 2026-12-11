use super::DynamicModule;
use std::sync::Arc;

#[derive(Clone)]
pub struct ForwardReference(Arc<dyn Fn() -> Result<DynamicModule, String> + Send + Sync>);
impl ForwardReference {
    pub fn new(
        factory: impl Fn() -> Result<DynamicModule, String> + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(factory))
    }
    pub fn resolve(&self) -> Result<DynamicModule, String> {
        (self.0)()
    }
}
