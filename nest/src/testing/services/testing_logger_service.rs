//! Port path for upstream `packages/testing/services/testing-logger.service.ts`.

use crate::common::services::{ConsoleLogger, LogRecord, LoggerService};

#[derive(Debug, Default)]
pub struct TestingLogger {
    console_logger: ConsoleLogger,
}

impl TestingLogger {
    /// Port of upstream `TestingLogger.constructor()` using the `Testing` context.
    pub fn new() -> Self {
        Self {
            console_logger: ConsoleLogger::with_context("Testing"),
        }
    }

    pub fn records(&self) -> Vec<LogRecord> {
        self.console_logger.records()
    }
}

impl LoggerService for TestingLogger {
    /// Port of upstream `TestingLogger.log()` noop.
    fn log(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    /// Port of upstream `TestingLogger.error()` delegating to `ConsoleLogger.error()`.
    fn error(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.console_logger.error(message, optional_params);
    }

    /// Port of upstream `TestingLogger.warn()` noop.
    fn warn(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    /// Port of upstream `TestingLogger.debug()` noop.
    fn debug(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    /// Port of upstream `TestingLogger.verbose()` noop.
    fn verbose(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn fatal(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.console_logger.fatal(message, optional_params);
    }

    fn set_log_levels(&self, levels: Vec<crate::common::services::LogLevel>) {
        self.console_logger.set_log_levels(levels);
    }
}
