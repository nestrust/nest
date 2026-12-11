pub mod async_model_factory_interface;
pub mod model_definition_interface;
pub mod mongoose_options_interface;

pub use async_model_factory_interface::AsyncModelFactory;
pub use model_definition_interface::{DiscriminatorOptions, ModelDefinition};
pub use mongoose_options_interface::{
    MongooseModuleAsyncOptions, MongooseModuleFactoryOptions, MongooseModuleOptions,
    MongooseOptionsFactory,
};
