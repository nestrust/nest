//! Migration of the security hook ordering contract. Not yet executed.
use nest_core::adapters::{HttpRequest, MemoryHttpAdapter};
use nest_core::interfaces::module_definition_interface::NativeModule;
use nest_core::{Controller, Module, NestFactory, NestFactoryOptions};
use std::sync::Arc;

#[derive(Default)]
struct Handler;
#[Controller("hook")]
impl Handler {
    #[Post(":id")]
    fn submit(&self) -> String {
        "ok".into()
    }
}
#[Module(controllers = [Handler])]
#[derive(Default)]
struct Root;

#[tokio::test]
async fn security_headers_precede_csrf_and_route_matching_failures() {
    for csrf_first in [false, true] {
        let app = NestFactory::create(
            &Root::definition(),
            NestFactoryOptions::default(),
            Arc::new(MemoryHttpAdapter),
        )
        .await
        .unwrap();
        if csrf_first {
            app.enableCsrfProtection(Default::default()).unwrap();
            app.useSecurityHeaders(&Default::default()).unwrap();
        } else {
            app.useSecurityHeaders(&Default::default()).unwrap();
            app.enableCsrfProtection(Default::default()).unwrap();
        }
        for path in ["/hook/value", "/hook/%ZZ"] {
            let mut request = HttpRequest::new("POST", path);
            request.setHeader("Sec-Fetch-Site", "cross-site");
            let response = app.dispatch(request).await.unwrap();
            assert_eq!(response.status, Some(403));
            assert!(response.headers.contains_key("x-content-type-options"));
        }
        let response = app
            .dispatch(HttpRequest::new("POST", "/hook/%ZZ"))
            .await
            .unwrap();
        assert_eq!(response.status, Some(400));
        assert!(response.headers.contains_key("x-content-type-options"));
        app.close().await.unwrap();
    }
}
