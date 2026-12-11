//! Source: `sequelize-upstream/lib/sequelize.module.ts`.

use crate::common::ConnectionTokenInput;
use crate::entities_metadata_storage::EntitiesMetadataStorage;
use crate::exceptions::SequelizeResult;
use crate::interfaces::{ModelClass, SequelizeModuleAsyncOptions, SequelizeModuleOptions};
use crate::sequelize_constants::DEFAULT_CONNECTION_NAME;
use crate::sequelize_core_module::{SequelizeCoreModule, SequelizeDynamicModule};
use crate::sequelize_providers::create_sequelize_providers;

pub struct SequelizeModule;

impl SequelizeModule {
    pub fn for_root(
        options: Option<SequelizeModuleOptions>,
        name: Option<&str>,
    ) -> SequelizeResult<SequelizeDynamicModule> {
        let mut resolved_options = options.unwrap_or_default();
        if let Some(name) = name {
            resolved_options.name = Some(name.to_string());
        }
        let core = SequelizeCoreModule::for_root(resolved_options)?;
        Ok(SequelizeDynamicModule {
            module: "SequelizeModule".to_string(),
            imports: vec![core.module],
            providers: Vec::new(),
            exports: Vec::new(),
            global: false,
        })
    }

    pub fn for_feature(
        entities: Vec<ModelClass>,
        connection: Option<ConnectionTokenInput<'_>>,
    ) -> SequelizeResult<SequelizeDynamicModule> {
        let connection = connection.unwrap_or(ConnectionTokenInput::Name(DEFAULT_CONNECTION_NAME));
        let providers = create_sequelize_providers(&entities, Some(connection))?;
        let connection_name = match connection {
            ConnectionTokenInput::Name(name) => name.to_string(),
            ConnectionTokenInput::Options(options) => options
                .name
                .clone()
                .unwrap_or_else(|| DEFAULT_CONNECTION_NAME.to_string()),
        };
        EntitiesMetadataStorage::add_entities_by_connection(connection_name, entities);
        Ok(SequelizeDynamicModule {
            module: "SequelizeModule".to_string(),
            imports: Vec::new(),
            exports: providers
                .iter()
                .map(|provider| provider.provide.clone())
                .collect(),
            providers,
            global: false,
        })
    }

    pub fn for_root_async(
        options: SequelizeModuleAsyncOptions,
    ) -> SequelizeResult<SequelizeDynamicModule> {
        let core = SequelizeCoreModule::for_root_async(options)?;
        Ok(SequelizeDynamicModule {
            module: "SequelizeModule".to_string(),
            imports: vec![core.module],
            providers: Vec::new(),
            exports: Vec::new(),
            global: false,
        })
    }
}
