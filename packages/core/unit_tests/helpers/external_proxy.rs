use crate::unit_tests::support::executor::block_on;
use crate::{
    exceptions::{
        base_exception_filter::HttpError,
        external_exceptions_handler::{ExternalExceptionsHandler, ExternalFilterMetadata},
    },
    helpers::external_proxy::{ExternalCallback, ExternalErrorProxy},
    injector::instance_wrapper::Instance,
};
use std::sync::Arc;
#[test]
fn external_proxy_preserves_success_and_passes_error_context_to_filter() {
    let mut handler = ExternalExceptionsHandler::default();
    handler.setCustomFilters(vec![ExternalFilterMetadata {
        statuses: vec![403],
        func: Arc::new(|error, host| {
            Box::pin(async move {
                assert_eq!(host.getType(), "rpc");
                assert_eq!(error.status(), 403);
                let v = host
                    .getArgByIndex(0)
                    .unwrap()
                    .clone()
                    .downcast::<String>()
                    .unwrap();
                Ok(Some(v as Instance))
            })
        }),
    }]);
    let handler = Arc::new(handler);
    let callback: ExternalCallback =
        Arc::new(|_| Box::pin(async { Err(HttpError::new(403, "blocked")) }));
    let proxy = ExternalErrorProxy.createProxy(callback, handler.clone(), Some("rpc".into()));
    assert_eq!(
        *block_on(proxy(vec![Arc::new("input".to_owned())]))
            .unwrap()
            .downcast::<String>()
            .unwrap(),
        "input"
    );
    let success: ExternalCallback = Arc::new(|args| Box::pin(async move { Ok(args[0].clone()) }));
    let proxy = ExternalErrorProxy.createProxy(success, handler, None);
    assert_eq!(
        *block_on(proxy(vec![Arc::new(7usize)]))
            .unwrap()
            .downcast::<usize>()
            .unwrap(),
        7
    );
}
#[test]
fn external_proxy_rethrows_unhandled_errors() {
    let callback: ExternalCallback =
        Arc::new(|_| Box::pin(async { Err(HttpError::new(401, "unauthorized")) }));
    let proxy = ExternalErrorProxy.createProxy(
        callback,
        Arc::new(ExternalExceptionsHandler::default()),
        None,
    );
    assert_eq!(block_on(proxy(vec![])).unwrap_err().status(), 401);
}
