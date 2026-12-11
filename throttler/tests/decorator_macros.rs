#[throttler::Throttled]
impl CatsController {
    #[Throttle(10)]
    fn find_all() {}

    #[SkipThrottle]
    fn health() {}
}

struct CatsController;

#[test]
fn throttled_macro_collects_throttler_metadata() {
    let metadata = CatsController::throttler_metadata();
    assert_eq!(metadata[0].1.limits["default"], 10);
    assert!(metadata[1].1.skips["default"]);
}
