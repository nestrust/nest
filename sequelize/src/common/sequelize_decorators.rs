//! Source: `sequelize-upstream/lib/common/sequelize.decorators.ts`.

use crate::interfaces::{ModelClass, SequelizeModuleOptions};
use crate::sequelize_constants::DEFAULT_CONNECTION_NAME;

use super::{get_connection_token, get_model_token};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InjectionDescriptor {
    pub token: String,
}

#[derive(Clone, Copy)]
pub enum ConnectionTokenInput<'a> {
    Name(&'a str),
    Options(&'a SequelizeModuleOptions),
}

impl Default for ConnectionTokenInput<'_> {
    fn default() -> Self {
        Self::Name(DEFAULT_CONNECTION_NAME)
    }
}

impl<'a> From<&'a str> for ConnectionTokenInput<'a> {
    fn from(value: &'a str) -> Self {
        Self::Name(value)
    }
}

impl<'a> From<&'a SequelizeModuleOptions> for ConnectionTokenInput<'a> {
    fn from(value: &'a SequelizeModuleOptions) -> Self {
        Self::Options(value)
    }
}

pub fn inject_model(entity: &ModelClass, connection: Option<&str>) -> InjectionDescriptor {
    InjectionDescriptor {
        token: get_model_token(
            Some(entity),
            connection.unwrap_or(DEFAULT_CONNECTION_NAME).into(),
        )
        .expect("model token should be valid"),
    }
}

pub fn inject_connection(connection: Option<ConnectionTokenInput<'_>>) -> InjectionDescriptor {
    InjectionDescriptor {
        token: get_connection_token(connection.unwrap_or_default()),
    }
}

#[allow(non_snake_case)]
pub fn InjectModel(entity: &ModelClass, connection: Option<&str>) -> InjectionDescriptor {
    inject_model(entity, connection)
}

#[allow(non_snake_case)]
pub fn InjectConnection(connection: Option<ConnectionTokenInput<'_>>) -> InjectionDescriptor {
    inject_connection(connection)
}
