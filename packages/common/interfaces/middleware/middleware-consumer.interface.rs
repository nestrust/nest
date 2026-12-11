use super::MiddlewareConfigProxy;
pub trait MiddlewareConsumer {
    type Entry;
    type Config<'a>: MiddlewareConfigProxy
    where
        Self: 'a;
    fn apply(&mut self, middleware: Vec<Self::Entry>) -> Self::Config<'_>;
}
