/// A deliberately silent logger, matching the upstream preview/REPL logger.
#[derive(Clone, Copy, Default)]
pub struct SilentLogger;
impl SilentLogger {
    pub fn log(&self, _message: &str) {}
    pub fn error(&self, _message: &str) {}
    pub fn warn(&self, _message: &str) {}
    pub fn debug(&self, _message: &str) {}
    pub fn verbose(&self, _message: &str) {}
    pub fn fatal(&self, _message: &str) {}
    pub fn setLogLevels(&self, _levels: &[&str]) {}
}
