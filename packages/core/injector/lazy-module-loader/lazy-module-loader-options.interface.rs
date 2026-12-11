#[derive(Clone, Copy)]
pub struct LazyModuleLoaderLoadOptions {
    pub logger: bool,
}
impl Default for LazyModuleLoaderLoadOptions {
    fn default() -> Self {
        Self { logger: true }
    }
}
