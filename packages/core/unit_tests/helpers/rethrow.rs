use crate::helpers::rethrow::rethrow;
use std::sync::Arc;
#[test]
fn preserves_error_payload() {
    let original = Arc::new(String::from("custom error"));
    let result = rethrow::<(), _>(original.clone()).unwrap_err();
    assert!(Arc::ptr_eq(&result, &original));
    assert_eq!(rethrow::<(), _>(42), Err(42));
    assert_eq!(rethrow::<(), _>("error"), Err("error"));
    assert_eq!(rethrow::<(), _>(None::<u32>), Err(None));
}

#[test]
fn callback_boundary_preserves_values_errors_and_pending_then_panic() {
    use crate::helpers::rethrow::invoke_callback;
    use crate::unit_tests::support::executor::block_on;
    use std::{
        future::{poll_fn, ready},
        task::Poll,
    };
    assert_eq!(block_on(invoke_callback(|| ready(5))), Ok(5));
    assert_eq!(
        block_on(invoke_callback(|| ready(Err::<(), _>("typed error")))),
        Ok(Err("typed error"))
    );
    assert!(
        block_on(invoke_callback(|| -> std::future::Ready<()> {
            panic!("sensitive")
        }))
        .is_err()
    );
    let mut first = true;
    let result = block_on(invoke_callback(|| {
        poll_fn(|cx| {
            if first {
                first = false;
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                panic!("private future panic");
                #[allow(unreachable_code)]
                Poll::Ready(())
            }
        })
    }));
    assert_eq!(result, Err("application callback panicked".into()));
}
