#[path = "elasticsearch/elasticsearch.module.rs"]
mod elasticsearch_module;
#[path = "graphql/graphql.module.rs"]
mod graphql_module;
#[path = "mongoose/mongoose.module.rs"]
mod mongoose_module;
#[path = "sequelize/sequelize.module.rs"]
mod sequelize_module;

pub use elasticsearch_module::ElasticsearchModule;
pub use graphql_module::{GraphQLModule, get_graphql_token};
pub use mongoose_module::{
    MongooseModule, get_mongoose_connection_token, get_mongoose_model_token,
};
pub use sequelize_module::{SequelizeModule, get_sequelize_token};
pub use {elasticsearch_nest, graphql_nest, mongodb, mongoose_nest, sea_orm, sequelize};

use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeProvider},
};

fn module<T: Default + Send + Sync + 'static>(
    name: &str,
    token: InjectionToken,
    provider: NativeProvider,
) -> ModuleDefinition {
    let mut metadata = ModuleMetadata::new::<T>(name);
    metadata.exports.push(token);
    metadata.providers.push(provider);
    ModuleDefinition::dynamic_module(metadata)
}
