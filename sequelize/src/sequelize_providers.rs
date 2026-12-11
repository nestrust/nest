//! Source: `sequelize-upstream/lib/sequelize.providers.ts`.

use crate::common::{ConnectionTokenInput, get_connection_token, get_model_token};
use crate::exceptions::SequelizeResult;
use crate::interfaces::ModelClass;
use crate::sequelize_constants::DEFAULT_CONNECTION_NAME;
use crate::sequelize_core_module::SequelizeProvider;

pub fn create_sequelize_providers(
    entities: &[ModelClass],
    connection: Option<ConnectionTokenInput<'_>>,
) -> SequelizeResult<Vec<SequelizeProvider>> {
    let connection = connection.unwrap_or(ConnectionTokenInput::Name(DEFAULT_CONNECTION_NAME));
    entities
        .iter()
        .map(|entity| {
            Ok(SequelizeProvider {
                provide: get_model_token(Some(entity), connection)?,
                use_factory: "ModelRepositoryFactory".to_string(),
                inject: vec![get_connection_token(connection)],
                target_model: Some(entity.name().to_string()),
            })
        })
        .collect()
}

pub use create_sequelize_providers as createSequelizeProviders;
