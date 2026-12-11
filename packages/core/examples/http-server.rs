use nest_core::interfaces::module_definition_interface::NativeModule;
use nest_core::{Controller, Injectable, Json, Module, NestFactory, NestFactoryOptions};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
#[derive(Serialize, Deserialize)]
struct Greeting {
    name: String,
}
#[derive(Default)]
#[Injectable]
struct GreetingService;
impl GreetingService {
    fn hello(&self, name: &str) -> String {
        format!("Hello {name}!")
    }
}
struct AppController {
    service: Arc<GreetingService>,
}
#[Controller("api")]
impl AppController {
    #[Inject]
    fn new(service: Arc<GreetingService>) -> Self {
        Self { service }
    }
    #[Get("hello")]
    fn hello(&self) -> String {
        self.service.hello("Nest Rust")
    }
    #[Post("hello")]
    fn greet(&self, #[Body(json)] value: Greeting) -> Json<serde_json::Value> {
        Json(serde_json::json!({"message": self.service.hello(&value.name)}))
    }
}
#[Module(providers=[GreetingService],controllers=[AppController])]
#[derive(Default)]
struct AppModule;
#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), String> {
    let app =
        NestFactory::createHttp(&AppModule::definition(), NestFactoryOptions::default()).await?;
    app.listenWithHost(3000, "127.0.0.1").await?;
    println!("Listening at {}", app.getUrl().await?);
    app.waitForShutdownSignal().await
}
