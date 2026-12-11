use crate::router::rejected_by_pipes::{RejectedByPipes, isRejectedByPipes, markRejectedByPipes};
#[test]
fn marker_is_per_request() {
    let a = RejectedByPipes::default();
    let b = RejectedByPipes::default();
    assert!(!isRejectedByPipes(Some(&a)));
    markRejectedByPipes(Some(&a));
    assert!(isRejectedByPipes(Some(&a)));
    assert!(!isRejectedByPipes(Some(&b)));
    markRejectedByPipes(None);
    assert!(!isRejectedByPipes(None));
}
