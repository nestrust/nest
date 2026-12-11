use crate::TestingModuleBuilder;
use nest_core::IEntryNestModule;

pub struct Test;
impl Test {
    pub fn createTestingModule(module: impl Into<IEntryNestModule>) -> TestingModuleBuilder {
        TestingModuleBuilder::new(module.into())
    }
}
