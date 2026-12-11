pub fn rethrow<T, E>(err: E) -> Result<T, E> {
    Err(err)
}

/// Convert an unwinding Rust callback/future panic into a native error. This is
/// a boundary for application callbacks, not a recovery guarantee for
/// panic=abort or a panic from a destructor. The panic hook still runs.
pub async fn invoke_callback<F, Fut, T>(callback: F) -> Result<T, String>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = T>,
{
    use std::{
        future::poll_fn,
        panic::{AssertUnwindSafe, catch_unwind},
        task::Poll,
    };
    let mut future = Box::pin(
        catch_unwind(AssertUnwindSafe(callback))
            .map_err(|_| "application callback panicked".to_owned())?,
    );
    poll_fn(
        |cx| match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(cx))) {
            Ok(Poll::Pending) => Poll::Pending,
            Ok(Poll::Ready(value)) => Poll::Ready(Ok(value)),
            Err(_) => Poll::Ready(Err("application callback panicked".into())),
        },
    )
    .await
}
