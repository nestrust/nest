use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
/// Rust uses shared ownership so the original instance survives a failed decorator.
pub fn makeSafeInstanceDecorator<T: Send + Sync + ?Sized + 'static>(
    decorator: impl Fn(Arc<T>) -> Result<Arc<T>, String> + Send + Sync + 'static,
) -> impl Fn(Arc<T>) -> Arc<T> + Send + Sync {
    move |target| match catch_unwind(AssertUnwindSafe(|| decorator(target.clone()))) {
        Ok(Ok(value)) => value,
        Ok(Err(err)) => {
            eprintln!(
                "InstrumentLogger: instanceDecorator failed ({err}); using original instance"
            );
            target
        }
        Err(_) => {
            eprintln!("InstrumentLogger: instanceDecorator panicked; using original instance");
            target
        }
    }
}
