use std::future::Future;
pub fn MISSING_REQUIRED_DEPENDENCY(defaultPlatform: &str, transport: &str) -> String {
    format!(
        "No driver ({transport}) has been selected. Link the {defaultPlatform} native adapter and supply a loader."
    )
}
/// Native crates are linked at build time: loader is the explicit Rust analogue of import().
pub async fn loadAdapter<T, E: std::fmt::Display, F: Future<Output = Result<T, E>>>(
    defaultPlatform: &str,
    transport: &str,
    loaderFn: impl FnOnce() -> F,
) -> Result<T, String> {
    let message = || MISSING_REQUIRED_DEPENDENCY(defaultPlatform, transport);
    match crate::helpers::rethrow::invoke_callback(loaderFn).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(format!("{}: {error}", message())),
        Err(error) => Err(format!("{}: {error}", message())),
    }
}
