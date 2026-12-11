//! Port map for upstream `lib/mongoose.module.ts`.

use serde::{Deserialize, Serialize};

use crate::{
    interfaces::{
        AsyncModelFactory, ModelDefinition, MongooseModuleAsyncOptions, MongooseModuleOptions,
    },
    mongoose_core_module::MongooseCoreModule,
    mongoose_providers::{Provider, createMongooseAsyncProviders, createMongooseProviders},
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicModule {
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<Provider>,
}

pub struct MongooseModule;

impl MongooseModule {
    pub fn forRoot(uri: impl Into<String>, mut options: MongooseModuleOptions) -> DynamicModule {
        options.uri = Some(uri.into());
        DynamicModule {
            module: "MongooseModule".to_string(),
            imports: vec![MongooseCoreModule::forRoot(options).module],
            providers: Vec::new(),
            exports: Vec::new(),
        }
    }

    pub fn for_root(uri: impl Into<String>, options: MongooseModuleOptions) -> DynamicModule {
        Self::forRoot(uri, options)
    }

    pub fn forRootAsync(options: MongooseModuleAsyncOptions) -> DynamicModule {
        DynamicModule {
            module: "MongooseModule".to_string(),
            imports: vec![MongooseCoreModule::forRootAsync(options).module],
            providers: Vec::new(),
            exports: Vec::new(),
        }
    }

    pub fn for_root_async(options: MongooseModuleAsyncOptions) -> DynamicModule {
        Self::forRootAsync(options)
    }

    pub fn forFeature(models: Vec<ModelDefinition>, connectionName: Option<&str>) -> DynamicModule {
        let providers = createMongooseProviders(connectionName, models);
        DynamicModule {
            module: "MongooseModule".to_string(),
            imports: Vec::new(),
            providers: providers.clone(),
            exports: providers,
        }
    }

    pub fn for_feature(
        models: Vec<ModelDefinition>,
        connection_name: Option<&str>,
    ) -> DynamicModule {
        Self::forFeature(models, connection_name)
    }

    pub fn forFeatureAsync(
        factories: Vec<AsyncModelFactory>,
        connectionName: Option<&str>,
    ) -> DynamicModule {
        let providers = createMongooseAsyncProviders(connectionName, factories.clone());
        let mut imports = Vec::new();
        for factory in factories {
            for import in factory.imports {
                if !imports.contains(&import) {
                    imports.push(import);
                }
            }
        }
        DynamicModule {
            module: "MongooseModule".to_string(),
            imports,
            providers: providers.clone(),
            exports: providers,
        }
    }

    pub fn for_feature_async(
        factories: Vec<AsyncModelFactory>,
        connection_name: Option<&str>,
    ) -> DynamicModule {
        Self::forFeatureAsync(factories, connection_name)
    }
}
