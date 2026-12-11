//! Port path for upstream `packages/testing/test.ts`.

use crate::core::ModuleMetadata;

use super::testing_module_builder::TestingModuleBuilder;

pub struct Test;

impl Test {
    pub fn create_testing_module(metadata: ModuleMetadata) -> TestingModuleBuilder {
        TestingModuleBuilder::new(metadata)
    }
}
