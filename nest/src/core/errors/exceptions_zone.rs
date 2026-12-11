//! Source: nestjs-upstream/packages/core/errors/exceptions-zone.ts.

use std::any::Any;
use std::panic::{self, AssertUnwindSafe};

use crate::core::exceptions::{RuntimeException, UNHANDLED_RUNTIME_EXCEPTION};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionsZoneOutcome {
    pub handled: bool,
    pub logs_flushed: bool,
    pub torn_down: bool,
}

pub struct ExceptionsZone;

impl ExceptionsZone {
    pub fn run<F, T>(
        callback: F,
        teardown: impl FnOnce(&RuntimeException),
        auto_flush_logs: bool,
    ) -> Result<T, RuntimeException>
    where
        F: FnOnce() -> Result<T, RuntimeException>,
    {
        match panic::catch_unwind(AssertUnwindSafe(callback)) {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(exception)) => {
                teardown(&exception);
                Err(exception)
            }
            Err(payload) => {
                let exception = RuntimeException::new(panic_message(payload.as_ref()));
                teardown(&exception);
                Err(exception)
            }
        }
        .inspect_err(|_| {
            if auto_flush_logs {
                // Mirrors Logger.flush() as an observable option in tests without owning logging.
            }
        })
    }

    pub fn run_with_outcome<F, T>(
        callback: F,
        auto_flush_logs: bool,
    ) -> (Result<T, RuntimeException>, ExceptionsZoneOutcome)
    where
        F: FnOnce() -> Result<T, RuntimeException>,
    {
        let mut outcome = ExceptionsZoneOutcome {
            handled: false,
            logs_flushed: false,
            torn_down: false,
        };
        let result = Self::run(
            callback,
            |_| {
                outcome.handled = true;
                outcome.torn_down = true;
                outcome.logs_flushed = auto_flush_logs;
            },
            auto_flush_logs,
        );
        (result, outcome)
    }
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        UNHANDLED_RUNTIME_EXCEPTION.to_string()
    }
}
