#[derive(Clone, Copy, Debug, Default)]
pub struct NoopLogger;

impl NoopLogger {
    pub fn error(&self, _message: &str) {}
    pub fn log(&self, _message: &str) {}
    pub fn warn(&self, _message: &str) {}
}

pub const NOOP_LOGGER: NoopLogger = NoopLogger;
