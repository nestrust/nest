#![forbid(unsafe_code)]
#![allow(non_snake_case)]
pub mod test;
#[path = "testing-module.rs"]
pub mod testing_module;
#[path = "testing-module.builder.rs"]
pub mod testing_module_builder;
pub use test::Test;
pub use testing_module::TestingModule;
pub use testing_module_builder::{
    OverrideBy, OverrideByFactoryOptions, OverrideModule, TestingModuleBuilder,
    TestingModuleOptions,
};
