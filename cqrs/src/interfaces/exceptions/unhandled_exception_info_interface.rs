#[derive(Debug)]
pub struct UnhandledExceptionInfo<Cause, Exception> {
    pub cause: Cause,
    pub exception: Exception,
}
