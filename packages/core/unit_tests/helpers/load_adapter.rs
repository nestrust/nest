use crate::{helpers::load_adapter::loadAdapter, unit_tests::support::executor::block_on};
#[test]
fn linked_adapter_loader_success_and_error() {
    assert_eq!(
        block_on(loadAdapter("native-http", "http", || async {
            Ok::<_, String>(7)
        }))
        .unwrap(),
        7
    );
    let e = block_on(loadAdapter("native-http", "http", || async {
        Err::<(), _>("missing")
    }))
    .unwrap_err();
    assert!(e.contains("No driver (http)"));
    assert!(e.contains("native-http"));
}
