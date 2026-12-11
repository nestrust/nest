use crate::{
    errors::{exception_handler::ExceptionHandler, exceptions_zone::ExceptionsZone},
    unit_tests::support::executor::block_on,
};
use std::sync::{Arc, Mutex};
#[test]
fn exception_zone_logs_flushes_and_tears_down_in_order() {
    let events = Arc::new(Mutex::new(vec![]));
    let sink = events.clone();
    let zone = ExceptionsZone::new(ExceptionHandler::new(Arc::new(move |e| {
        sink.lock().unwrap().push(e.to_owned())
    })));
    let result = zone.run(
        || Err::<(), _>("failure"),
        |_| events.lock().unwrap().push("teardown".into()),
        Some(|| events.lock().unwrap().push("flush".into())),
    );
    assert_eq!(result, Err("failure"));
    assert_eq!(*events.lock().unwrap(), ["failure", "flush", "teardown"]);
    events.lock().unwrap().clear();
    assert_eq!(
        block_on(zone.asyncRun(
            || async { Ok::<_, String>(7) },
            |_| panic!("teardown"),
            Some(|| panic!("flush"))
        )),
        Ok(7)
    );
    assert!(events.lock().unwrap().is_empty());
    let _ = block_on(zone.asyncRun(
        || async { Err::<(), _>("async error") },
        |_| events.lock().unwrap().push("teardown".into()),
        None::<fn()>,
    ));
    assert_eq!(*events.lock().unwrap(), ["async error", "teardown"]);
}
