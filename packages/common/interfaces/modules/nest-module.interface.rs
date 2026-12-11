use crate::MiddlewareConsumer;
pub trait NestModule<C: MiddlewareConsumer, R>: Send + Sync + 'static {
    fn configure(&self, consumer: &mut C, module: R) -> Result<(), String>;
}
