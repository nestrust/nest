//! Source: nestjs-upstream/packages/core/injector/helpers/silent-logger.ts.

use crate::common::services::{LogLevel, LoggerService};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SilentLogger;

impl LoggerService for SilentLogger {
    fn log(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn error(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn warn(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn debug(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn verbose(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn fatal(&self, _message: impl Into<String>, _optional_params: &[&str]) {}

    fn set_log_levels(&self, _levels: Vec<LogLevel>) {}
}
