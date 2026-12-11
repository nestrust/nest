//! Source: `sequelize-upstream/lib/entities-metadata.storage.ts`.

use std::collections::HashMap;
use std::sync::Mutex;

use once_cell::sync::Lazy;

use crate::common::get_connection_name;
use crate::interfaces::{ModelClass, SequelizeModuleOptions};
use crate::sequelize_constants::DEFAULT_CONNECTION_NAME;

static STORAGE: Lazy<Mutex<HashMap<String, Vec<ModelClass>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionToken {
    Name(String),
    Options(SequelizeModuleOptionsToken),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequelizeModuleOptionsToken {
    pub name: Option<String>,
}

impl From<&str> for ConnectionToken {
    fn from(value: &str) -> Self {
        Self::Name(value.to_string())
    }
}

impl From<String> for ConnectionToken {
    fn from(value: String) -> Self {
        Self::Name(value)
    }
}

impl From<&SequelizeModuleOptions> for ConnectionToken {
    fn from(value: &SequelizeModuleOptions) -> Self {
        Self::Options(SequelizeModuleOptionsToken {
            name: value.name.clone(),
        })
    }
}

impl ConnectionToken {
    pub fn name(&self) -> String {
        match self {
            Self::Name(name) => name.clone(),
            Self::Options(options) => get_connection_name(&SequelizeModuleOptions {
                name: options.name.clone(),
                ..SequelizeModuleOptions::default()
            }),
        }
    }
}

pub struct EntitiesMetadataStorage;

impl EntitiesMetadataStorage {
    pub fn add_entities_by_connection(
        connection: impl Into<ConnectionToken>,
        entities: Vec<ModelClass>,
    ) {
        let connection_token = connection.into().name();
        if connection_token.is_empty() {
            return;
        }
        let mut storage = STORAGE.lock().expect("entities metadata storage lock");
        let collection = storage.entry(connection_token).or_default();
        for entity in entities {
            if !collection.contains(&entity) {
                collection.push(entity);
            }
        }
    }

    pub fn get_entities_by_connection(connection: impl Into<ConnectionToken>) -> Vec<ModelClass> {
        let connection_token = connection.into().name();
        if connection_token.is_empty() {
            return Vec::new();
        }
        STORAGE
            .lock()
            .expect("entities metadata storage lock")
            .get(&connection_token)
            .cloned()
            .unwrap_or_default()
    }

    pub fn clear() {
        STORAGE
            .lock()
            .expect("entities metadata storage lock")
            .clear();
    }

    pub fn default_entities() -> Vec<ModelClass> {
        Self::get_entities_by_connection(DEFAULT_CONNECTION_NAME)
    }
}
