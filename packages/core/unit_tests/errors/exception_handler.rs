use crate::errors::{exception_handler::ExceptionHandler, exceptions::RuntimeException};
use std::sync::{Arc, Mutex};
#[test]
fn exception_handler_logs_the_error_message() {
    let messages = Arc::new(Mutex::new(vec![]));
    let sink = messages.clone();
    let handler = ExceptionHandler::new(Arc::new(move |s| sink.lock().unwrap().push(s.to_owned())));
    handler.handle(&RuntimeException::new("msg"));
    assert_eq!(*messages.lock().unwrap(), ["msg"]);
}
