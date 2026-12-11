use std::future::Future;
use std::time::Duration;

use thiserror::Error;

use crate::errors::AxiosError;
use crate::health_check::HealthCheckError;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("Timeout has occurred")]
pub struct TimeoutError;

pub async fn promiseTimeout<T, F>(ms: u64, future: F) -> Result<T, TimeoutError>
where
    F: Future<Output = T>,
{
    tokio::time::timeout(Duration::from_millis(ms), future)
        .await
        .map_err(|_| TimeoutError)
}

pub async fn sleep(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

pub fn isHealthCheckError(_err: &HealthCheckError) -> bool {
    true
}

pub fn isAxiosError(err: &AxiosError) -> bool {
    err.isAxiosError
}

pub fn isError<E: std::error::Error>(_err: &E) -> bool {
    true
}

pub fn checkPackages(packageNames: &[&str], reason: &str) -> Result<(), String> {
    if packageNames.is_empty() {
        return Ok(());
    }
    Err(format!(
        "The package(s) {} are missing. Please, make sure to install them to take advantage of {reason}.",
        packageNames.join(", ")
    ))
}

pub type Without<T, U> = (T, U);
pub type XOR<T, U> = Result<T, U>;
pub type PropType<TObj, TProp> = (TObj, TProp);
