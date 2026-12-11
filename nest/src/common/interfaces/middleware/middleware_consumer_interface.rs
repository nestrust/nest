//! Port path for upstream `packages/common/interfaces/middleware/middleware-consumer.interface`.

pub trait MiddlewareConsumer {
    fn apply(&mut self, _middleware: Vec<String>) {}
}
