use nest_core::{
    hooks::NativeLifecycle,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use sea_orm::DatabaseConnection;
use sequelize::{
    ConnectionTokenInput, SequelizeConnectionFactory, SequelizeCoreModule, SequelizeModuleOptions,
    SequelizeResult, get_connection_token,
};
use std::sync::Arc;

pub fn get_sequelize_token(name: Option<&str>) -> InjectionToken {
    InjectionToken::named(get_connection_token(ConnectionTokenInput::Name(
        name.unwrap_or("default"),
    )))
}

#[derive(Default)]
pub struct SequelizeModule;

impl SequelizeModule {
    pub async fn for_root(
        options: SequelizeModuleOptions,
        factory: Option<SequelizeConnectionFactory>,
    ) -> SequelizeResult<ModuleDefinition> {
        let token = get_sequelize_token(options.name.as_deref());
        let close = options.auto_close_connection;
        let db = SequelizeCoreModule::create_connection_factory(options, factory).await?;
        let mut provider =
            NativeProvider::value(token.clone(), "SequelizeConnection", Arc::new(db));
        if close {
            provider = provider.with_lifecycle(NativeLifecycle {
                onApplicationShutdown: Some(Arc::new(|value, _| {
                    Box::pin(async move {
                        let db = value
                            .downcast::<DatabaseConnection>()
                            .map_err(|_| "invalid Sequelize provider")?;
                        db.as_ref()
                            .clone()
                            .close()
                            .await
                            .map_err(|error| error.to_string())
                    })
                })),
                ..Default::default()
            });
        }
        Ok(crate::module::<Self>("SequelizeModule", token, provider))
    }
}
