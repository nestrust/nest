pub mod entity_class_or_schema_type;
pub mod sequelize_options_interface;

pub use entity_class_or_schema_type::ModelClass;
pub use sequelize_options_interface::{
    SequelizeConnectionFactory, SequelizeModuleAsyncOptions, SequelizeModuleOptions,
    SequelizeOptionsFactory,
};
