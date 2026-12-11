use std::sync::Arc;

pub type ErrorLogStyle = &'static str;

#[derive(Clone)]
pub enum TerminusLogger {
    Enabled,
    Disabled,
    Custom(Arc<dyn TerminusLogSink>),
}

pub trait TerminusLogSink: Send + Sync {
    fn error(&self, message: &str);
    fn log(&self, message: &str);
}

#[derive(Clone)]
pub struct TerminusModuleOptions {
    pub errorLogStyle: Option<ErrorLogStyle>,
    pub gracefulShutdownTimeoutMs: Option<u64>,
    pub logger: TerminusLogger,
}

impl Default for TerminusModuleOptions {
    fn default() -> Self {
        Self {
            errorLogStyle: None,
            gracefulShutdownTimeoutMs: None,
            logger: TerminusLogger::Enabled,
        }
    }
}

pub type TerminusAsyncModuleOptions = TerminusModuleOptions;

pub trait TerminusOptionsFactory: Send + Sync {
    fn createTerminusOptions(&self) -> TerminusModuleOptions;
}

#[derive(Default, Clone)]
pub struct TerminusAsyncOptions {
    pub imports: Vec<String>,
    pub options: TerminusModuleOptions,
}
