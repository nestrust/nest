use crate::helpers::without_stack_trace::withoutStackTrace;
#[test]
fn returns_constructor_value_and_propagates_panic() {
    assert_eq!(
        withoutStackTrace(|| "Cannot GET /unknown".to_string()),
        "Cannot GET /unknown"
    );
    let failed = std::panic::catch_unwind(|| withoutStackTrace(|| panic!("failed")));
    assert!(failed.is_err());
    assert_eq!(withoutStackTrace(|| 7), 7);
}
