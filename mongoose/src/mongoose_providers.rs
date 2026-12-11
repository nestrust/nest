//! Port map for upstream `lib/mongoose.providers.ts`.

use serde::{Deserialize, Serialize};

use crate::{
    common::{getConnectionToken, getModelToken},
    interfaces::{AsyncModelFactory, ModelDefinition},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    Class,
    Value,
    Factory,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
    pub inject: Vec<String>,
    pub model_name: Option<String>,
    pub collection: Option<String>,
    pub discriminator_value: Option<String>,
}

impl Provider {
    pub fn factory(provide: impl Into<String>, inject: Vec<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Factory,
            inject,
            model_name: None,
            collection: None,
            discriminator_value: None,
        }
    }
}

pub fn createMongooseProviders(
    connectionName: Option<&str>,
    options: Vec<ModelDefinition>,
) -> Vec<Provider> {
    let mut providers = Vec::new();
    for option in options {
        for discriminator in &option.discriminators {
            providers.push(Provider {
                provide: getModelToken(&discriminator.name, connectionName),
                kind: ProviderKind::Factory,
                inject: vec![getModelToken(&option.name, connectionName)],
                model_name: Some(discriminator.name.clone()),
                collection: None,
                discriminator_value: discriminator.value.clone(),
            });
        }
        providers.push(Provider {
            provide: getModelToken(&option.name, connectionName),
            kind: ProviderKind::Factory,
            inject: vec![getConnectionToken(connectionName)],
            model_name: Some(option.name),
            collection: option.collection,
            discriminator_value: None,
        });
    }
    providers
}

pub fn create_mongoose_providers(
    connection_name: Option<&str>,
    options: Vec<ModelDefinition>,
) -> Vec<Provider> {
    createMongooseProviders(connection_name, options)
}

pub fn createMongooseAsyncProviders(
    connectionName: Option<&str>,
    modelFactories: Vec<AsyncModelFactory>,
) -> Vec<Provider> {
    let mut providers = Vec::new();
    for option in modelFactories {
        let mut inject = vec![getConnectionToken(connectionName)];
        inject.extend(option.inject.clone());
        providers.push(Provider {
            provide: getModelToken(&option.name, connectionName),
            kind: ProviderKind::Factory,
            inject,
            model_name: Some(option.name.clone()),
            collection: option.collection.clone(),
            discriminator_value: None,
        });
        for discriminator in &option.discriminators {
            providers.push(Provider {
                provide: getModelToken(&discriminator.name, connectionName),
                kind: ProviderKind::Factory,
                inject: vec![getModelToken(&option.name, connectionName)],
                model_name: Some(discriminator.name.clone()),
                collection: None,
                discriminator_value: discriminator.value.clone(),
            });
        }
    }
    providers
}

pub fn create_mongoose_async_providers(
    connection_name: Option<&str>,
    model_factories: Vec<AsyncModelFactory>,
) -> Vec<Provider> {
    createMongooseAsyncProviders(connection_name, model_factories)
}
