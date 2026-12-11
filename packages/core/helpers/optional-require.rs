use std::future::Future;
/// A compile-time linked optional integration, selected through an explicit loader.
pub async fn optionalRequire<T, E, F: Future<Output = Result<T, E>>>(
    _packageName: &str,
    loaderFn: impl FnOnce() -> F,
) -> Option<T> {
    crate::helpers::rethrow::invoke_callback(loaderFn)
        .await
        .ok()?
        .ok()
}
