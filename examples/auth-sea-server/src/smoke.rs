use axum::Json;
use axum::routing::get;
use axum::{Router, extract::State};
use serde_json::{Value, json};

use crate::app_module::AppState;

pub struct SmokeModule;

impl SmokeModule {
    pub fn routes() -> Router<AppState> {
        Router::new().route("/smoke", get(SmokeController::check))
    }
}

struct SmokeController;

impl SmokeController {
    async fn check(State(state): State<AppState>) -> Json<Value> {
        let _ = state
            .cache
            .set("smoke", json!({"ok": true}), Some(5_000))
            .await;
        let cache_value = state.cache.get("smoke").await.ok().flatten();
        let emitted = state
            .events
            .emit_single("auth.smoke", json!({"library": "event-emitter"}))
            .unwrap_or_default();

        Json(json!({
            "cache": cache_value,
            "events_emitted": emitted,
            "cqrs": run_cqrs_smoke(),
            "modules": SmokeService::module_surface()
        }))
    }
}

struct SmokeService;

impl SmokeService {
    fn module_surface() -> Value {
        let mut swagger_builder = swagger::DocumentBuilder::new();
        let swagger_doc = swagger_builder
            .setTitle("Nestrs Auth SEA Example")
            .setVersion("0.1.0")
            .build();
        let schedule_module = schedule::ScheduleModule::forRoot(None);
        use nest_core::interfaces::module_definition_interface::ModuleDefinition;
        let passport_module = passport::PassportModule::register(std::sync::Arc::new(
            passport::PassportRegistry::new(),
        ));
        let sea_token = sea::data_sources::get_data_source_token(
            sea::data_sources::DataSourceTokenInput::Name("example"),
        );
        let sequelize_token =
            sequelize::get_connection_token(sequelize::ConnectionTokenInput::Name("example"));
        let mongoose_token = mongoose::getConnectionToken(Some("example"));
        let http_module = axios::HttpClientModule::for_root(Default::default());
        let static_module = serve_static::ServeStaticModule::forRoot(vec![
            serve_static::ServeStaticModuleOptions {
                rootPath: Some("public".into()),
                serveRoot: Some("/public".to_string()),
                ..Default::default()
            },
        ]);
        let terminus_module = terminus::TerminusModule::forRoot(Default::default());
        let update_user_dto = mapped_types::MappedType::new("UpdateUserDto");
        let mapped = mapped_types::PartialType(&update_user_dto, Default::default());
        let transformed = class_transformer::instanceToPlain(json!({"user": "ok"}), None)
            .unwrap_or_else(|_| json!({"user": "transform-error"}));
        let graphql_options = graphql::GqlModuleOptions::default();

        json!({
            "axios": matches!(http_module, ModuleDefinition::Dynamic(_)).then_some("HttpClientModule"),
            "class_transformer": transformed,
            "class_validator": class_validator::validate_named("isString", &json!("user")),
            "graphql_path": graphql_options.path,
            "mapped_types": mapped.name,
            "mongoose_token": mongoose_token,
            "nest_route": "/smoke",
            "passport": matches!(passport_module, ModuleDefinition::Dynamic(_)).then_some("PassportModule"),
            "schedule": schedule_module.module,
            "sea_token": sea_token,
            "sequelize_token": sequelize_token,
            "serve_static": static_module.module,
            "swagger_title": swagger_doc["info"]["title"],
            "terminus": terminus_module.module
        })
    }
}

fn run_cqrs_smoke() -> String {
    struct PingCommand;
    struct PingHandler;
    impl cqrs::CommandHandler<PingCommand, String> for PingHandler {
        fn execute(&self, _command: &PingCommand) -> String {
            "pong".to_string()
        }
    }
    let mut bus = cqrs::CommandBus::new();
    bus.bind::<PingCommand, String, _>(PingHandler);
    bus.execute::<PingCommand, String>(PingCommand)
        .unwrap_or_else(|err| err.to_string())
}
