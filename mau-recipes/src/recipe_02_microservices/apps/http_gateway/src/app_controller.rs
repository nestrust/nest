use super::app_service::{AppService, HelloResponses, StaticClientProxy};

#[derive(Debug, Clone, Default)]
pub struct AppController {
    app_service:
        AppService<StaticClientProxy, StaticClientProxy, StaticClientProxy, StaticClientProxy>,
}

impl AppController {
    pub fn new(
        app_service: AppService<
            StaticClientProxy,
            StaticClientProxy,
            StaticClientProxy,
            StaticClientProxy,
        >,
    ) -> Self {
        Self { app_service }
    }

    pub fn say_hello(&self) -> HelloResponses {
        self.app_service.say_hello()
    }
}
