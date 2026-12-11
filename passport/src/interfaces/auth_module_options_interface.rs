use crate::auth_guard::AuthStrategyType;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct IAuthModuleOptions {
    pub defaultStrategy: Option<AuthStrategyType>,
    pub session: Option<bool>,
    pub property: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

pub trait AuthOptionsFactory: Send + Sync {
    fn createAuthOptions(&self) -> IAuthModuleOptions;
}

#[derive(Clone, Default)]
pub struct AuthModuleAsyncOptions {
    pub imports: Vec<String>,
    pub useExisting: Option<String>,
    pub useClass: Option<String>,
    pub useFactory: Option<fn(Vec<Value>) -> IAuthModuleOptions>,
    pub inject: Vec<String>,
}

impl std::fmt::Debug for AuthModuleAsyncOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthModuleAsyncOptions")
            .field("imports", &self.imports)
            .field("useExisting", &self.useExisting)
            .field("useClass", &self.useClass)
            .field("useFactory", &self.useFactory.map(|_| "<factory>"))
            .field("inject", &self.inject)
            .finish()
    }
}

pub type AuthModuleOptions = IAuthModuleOptions;
