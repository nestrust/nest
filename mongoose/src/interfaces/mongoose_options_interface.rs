//! Port map for upstream `lib/interfaces/mongoose-options.interface.ts`.

use std::time::Duration;

use mongodb::options::ClientOptions;
use serde::{Deserialize, Serialize};

pub trait MongooseOptionsFactory {
    fn createMongooseOptions(&self) -> MongooseModuleOptions;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MongooseModuleOptions {
    pub uri: Option<String>,
    pub retryAttempts: Option<u32>,
    #[serde(with = "duration_millis_option", default)]
    pub retryDelay: Option<Duration>,
    pub connectionName: Option<String>,
    pub lazyConnection: Option<bool>,
    pub verboseRetryLog: Option<bool>,
    #[serde(skip)]
    pub clientOptions: Option<ClientOptions>,
}

impl Default for MongooseModuleOptions {
    fn default() -> Self {
        Self {
            uri: None,
            retryAttempts: None,
            retryDelay: Some(Duration::from_millis(3000)),
            connectionName: None,
            lazyConnection: None,
            verboseRetryLog: None,
            clientOptions: None,
        }
    }
}

pub type MongooseModuleFactoryOptions = MongooseModuleOptions;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MongooseModuleAsyncOptions {
    pub imports: Vec<String>,
    pub connectionName: Option<String>,
    pub useExisting: Option<String>,
    pub useClass: Option<String>,
    pub useFactory: bool,
    pub inject: Vec<String>,
    pub options: Option<MongooseModuleFactoryOptions>,
}

mod duration_millis_option {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(value: &Option<Duration>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value
            .map(|duration| duration.as_millis() as u64)
            .serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Duration>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<u64>::deserialize(deserializer).map(|value| value.map(Duration::from_millis))
    }
}
