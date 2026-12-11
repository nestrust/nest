use crate::{helpers::optional_require::optionalRequire, unit_tests::support::executor::block_on};
#[test]
fn optional_loader_keeps_success_and_returns_none_when_missing() {
    assert_eq!(
        block_on(optionalRequire("linked", || async { Ok::<_, String>(17) })),
        Some(17)
    );
    assert_eq!(
        block_on(optionalRequire("missing", || async {
            Err::<i32, _>("missing")
        })),
        None
    );
}
