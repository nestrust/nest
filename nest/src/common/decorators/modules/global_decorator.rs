use crate::common::decorators::modules::module_decorator::Module;

impl Module {
    pub fn global(mut self) -> Self {
        self.global = true;
        self
    }
}
