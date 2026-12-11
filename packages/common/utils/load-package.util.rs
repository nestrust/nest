use std::sync::OnceLock;

pub fn tryLoadPackage<T>(loader: impl FnOnce() -> Result<T, String>) -> Option<T> {
    loader().ok()
}
pub fn loadPackageSync<T>(
    packageName: &str,
    context: &str,
    loader: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    loader().map_err(|error| {
        format!("The \"{packageName}\" package is unavailable for {context}: {error}")
    })
}
pub async fn loadPackage<T, F>(packageName: &str, context: &str, loader: F) -> Result<T, String>
where
    F: Future<Output = Result<T, String>>,
{
    let result = loader.await;
    loadPackageSync(packageName, context, || result)
}
pub fn loadPackageCached<T>(cache: &OnceLock<T>, loader: impl FnOnce() -> T) -> &T {
    cache.get_or_init(loader)
}
