//! Port path for upstream `packages/common/interfaces/hooks/on-init.interface`.

pub trait OnModuleInit {
    fn on_module_init(&mut self) {}
}
