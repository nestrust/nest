//! Port map for upstream `lib/common/mongoose.utils.ts`.

use std::future::Future;
use std::time::Duration;

use crate::mongoose_constants::DEFAULT_DB_CONNECTION;

#[derive(Debug, thiserror::Error)]
#[error("operation failed after {attempts} attempt(s): {source}")]
pub struct RetryError<E>
where
    E: std::error::Error + Send + Sync + 'static,
{
    pub attempts: u32,
    #[source]
    pub source: E,
}

pub fn getModelToken(model: &str, connectionName: Option<&str>) -> String {
    match connectionName {
        None => format!("{model}Model"),
        Some(name) => format!("{}/{model}Model", getConnectionToken(Some(name))),
    }
}

pub fn get_model_token(model: &str, connection_name: Option<&str>) -> String {
    getModelToken(model, connection_name)
}

pub fn getConnectionToken(name: Option<&str>) -> String {
    match name {
        Some(name) if !name.is_empty() && name != DEFAULT_DB_CONNECTION => {
            format!("{name}Connection")
        }
        _ => DEFAULT_DB_CONNECTION.to_string(),
    }
}

pub fn get_connection_token(name: Option<&str>) -> String {
    getConnectionToken(name)
}

pub async fn handleRetry<T, E, Fut, Op>(
    retryAttempts: u32,
    retryDelay: Duration,
    verboseRetryLog: bool,
    mut operation: Op,
) -> Result<T, RetryError<E>>
where
    E: std::error::Error + Send + Sync + 'static,
    Fut: Future<Output = Result<T, E>>,
    Op: FnMut() -> Fut,
{
    let attempts = retryAttempts.max(1);
    let mut error_count = 0;

    loop {
        match operation().await {
            Ok(value) => return Ok(value),
            Err(error) => {
                error_count += 1;
                let verbose = if verboseRetryLog {
                    format!(" Message: {error}.")
                } else {
                    String::new()
                };
                let retry = if retryAttempts > 0 {
                    format!(" Retrying ({error_count})...")
                } else {
                    String::new()
                };
                eprintln!("Unable to connect to the database.{verbose}{retry}");

                if error_count >= attempts {
                    return Err(RetryError {
                        attempts: error_count,
                        source: error,
                    });
                }
                tokio::time::sleep(retryDelay).await;
            }
        }
    }
}

pub async fn handle_retry<T, E, Fut, Op>(
    retry_attempts: u32,
    retry_delay: Duration,
    verbose_retry_log: bool,
    operation: Op,
) -> Result<T, RetryError<E>>
where
    E: std::error::Error + Send + Sync + 'static,
    Fut: Future<Output = Result<T, E>>,
    Op: FnMut() -> Fut,
{
    handleRetry(retry_attempts, retry_delay, verbose_retry_log, operation).await
}
