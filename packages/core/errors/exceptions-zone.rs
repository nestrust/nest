use super::exception_handler::ExceptionHandler;
use std::future::Future;
/// Result-based exception boundary: Rust errors are not JS exceptions.
/// The default native caller propagates errors rather than terminating its host process.
#[derive(Default)]
pub struct ExceptionsZone {
    exceptionHandler: ExceptionHandler,
}
impl ExceptionsZone {
    pub fn new(exceptionHandler: ExceptionHandler) -> Self {
        Self { exceptionHandler }
    }
    fn finish<T, E: std::fmt::Display>(
        &self,
        result: Result<T, E>,
        teardown: impl FnOnce(&E),
        flush: Option<impl FnOnce()>,
    ) -> Result<T, E> {
        if let Err(error) = &result {
            self.exceptionHandler.handle(error);
            if let Some(flush) = flush {
                flush();
            }
            teardown(error);
        }
        result
    }
    pub fn run<T, E: std::fmt::Display>(
        &self,
        callback: impl FnOnce() -> Result<T, E>,
        teardown: impl FnOnce(&E),
        flush: Option<impl FnOnce()>,
    ) -> Result<T, E> {
        self.finish(callback(), teardown, flush)
    }
    pub async fn asyncRun<T, E: std::fmt::Display, F: Future<Output = Result<T, E>>>(
        &self,
        callback: impl FnOnce() -> F,
        teardown: impl FnOnce(&E),
        flush: Option<impl FnOnce()>,
    ) -> Result<T, E> {
        self.finish(callback().await, teardown, flush)
    }
}
