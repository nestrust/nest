use super::UnhandledExceptionInfo;

pub trait IUnhandledExceptionPublisher<Cause, Exception>: Send + Sync {
    type Output;

    fn publish(&mut self, info: UnhandledExceptionInfo<Cause, Exception>) -> Self::Output;
}
