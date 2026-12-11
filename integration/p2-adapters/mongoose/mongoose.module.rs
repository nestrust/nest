use mongoose_nest::{
    MongooseConnection, MongooseCoreModule, MongooseError, MongooseModuleFactoryOptions,
};
use nest_core::{
    hooks::NativeLifecycle,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::sync::Arc;

pub fn get_mongoose_connection_token(name: Option<&str>) -> InjectionToken {
    InjectionToken::named(mongoose_nest::getConnectionToken(name))
}

pub fn get_mongoose_model_token(model: &str, connection: Option<&str>) -> InjectionToken {
    InjectionToken::named(mongoose_nest::getModelToken(model, connection))
}

#[derive(Default)]
pub struct MongooseModule;

impl MongooseModule {
    pub async fn for_root(
        uri: &str,
        options: MongooseModuleFactoryOptions,
    ) -> Result<ModuleDefinition, MongooseError> {
        let name = get_mongoose_connection_token(options.connectionName.as_deref());
        let connection = MongooseCoreModule::createMongooseConnection(uri, options).await?;
        let provider =
            NativeProvider::value(name.clone(), "MongooseConnection", Arc::new(connection))
                .with_lifecycle(NativeLifecycle {
                    onApplicationShutdown: Some(Arc::new(|value, _| {
                        Box::pin(async move {
                            let connection = value
                                .downcast::<MongooseConnection>()
                                .map_err(|_| "invalid Mongoose provider")?;
                            if let Some(client) = &connection.client {
                                client.clone().shutdown().await;
                            }
                            Ok(())
                        })
                    })),
                    ..Default::default()
                });
        Ok(crate::module::<Self>("MongooseModule", name, provider))
    }

    pub fn for_feature<T: Send + Sync + 'static>(
        model: &str,
        connection: Option<&str>,
        collection: mongodb::Collection<T>,
    ) -> ModuleDefinition {
        let token = get_mongoose_model_token(model, connection);
        let provider = NativeProvider::value(token.clone(), "MongooseModel", Arc::new(collection));
        crate::module::<Self>("MongooseFeatures", token, provider)
    }
}
