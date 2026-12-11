//! Source: `sequelize-upstream/lib/common/sequelize.utils.ts`.

use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::time::{Duration, sleep};

use crate::common::sequelize_decorators::ConnectionTokenInput;
use crate::exceptions::{CircularDependencyException, SequelizeError, SequelizeResult};
use crate::interfaces::ModelClass;
use crate::sequelize_constants::{DEFAULT_CONNECTION_NAME, SEQUELIZE_CONNECTION_TOKEN};

static UNIQUE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn get_model_token(
    entity: Option<&ModelClass>,
    connection: ConnectionTokenInput<'_>,
) -> SequelizeResult<String> {
    let entity = entity.ok_or_else(|| CircularDependencyException::new(Some("@InjectModel()")))?;
    Ok(format!(
        "{}{}",
        get_connection_prefix(connection),
        entity.repository_name()
    ))
}

pub fn get_connection_token(connection: ConnectionTokenInput<'_>) -> String {
    match connection {
        ConnectionTokenInput::Name(DEFAULT_CONNECTION_NAME) => {
            SEQUELIZE_CONNECTION_TOKEN.to_string()
        }
        ConnectionTokenInput::Name(name) => format!("{name}Connection"),
        ConnectionTokenInput::Options(options) => match options.name.as_deref() {
            None | Some(DEFAULT_CONNECTION_NAME) => SEQUELIZE_CONNECTION_TOKEN.to_string(),
            Some(name) => format!("{name}Connection"),
        },
    }
}

pub fn get_connection_prefix(connection: ConnectionTokenInput<'_>) -> String {
    match connection {
        ConnectionTokenInput::Name(DEFAULT_CONNECTION_NAME) => String::new(),
        ConnectionTokenInput::Name(name) => format!("{name}_"),
        ConnectionTokenInput::Options(options) => match options.name.as_deref() {
            None | Some(DEFAULT_CONNECTION_NAME) => String::new(),
            Some(name) => format!("{name}_"),
        },
    }
}

pub async fn handle_retry<T, Fut, Factory, ShouldRetry>(
    retry_attempts: usize,
    retry_delay_ms: u64,
    connection_name: &str,
    verbose_retry_log: bool,
    mut factory: Factory,
    to_retry: Option<ShouldRetry>,
) -> SequelizeResult<T>
where
    Fut: Future<Output = SequelizeResult<T>>,
    Factory: FnMut() -> Fut,
    ShouldRetry: Fn(&SequelizeError) -> bool,
{
    let attempts = retry_attempts.max(1);
    let mut error_count = 0;
    loop {
        match factory().await {
            Ok(value) => return Ok(value),
            Err(error) => {
                if to_retry.as_ref().is_some_and(|to_retry| !to_retry(&error)) {
                    return Err(error);
                }
                error_count += 1;
                let connection_info = if connection_name == DEFAULT_CONNECTION_NAME {
                    String::new()
                } else {
                    format!(" ({connection_name})")
                };
                let verbose_message = if verbose_retry_log {
                    format!(" Message: {error}.")
                } else {
                    String::new()
                };
                eprintln!(
                    "Unable to connect to the database{connection_info}.{verbose_message} Retrying ({error_count})..."
                );
                if error_count >= attempts {
                    return Err(error);
                }
                sleep(Duration::from_millis(retry_delay_ms)).await;
            }
        }
    }
}

pub fn get_connection_name(options: &crate::interfaces::SequelizeModuleOptions) -> String {
    options
        .name
        .clone()
        .unwrap_or_else(|| DEFAULT_CONNECTION_NAME.to_string())
}

pub fn generate_string() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let counter = UNIQUE_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}-{counter:x}")
}
