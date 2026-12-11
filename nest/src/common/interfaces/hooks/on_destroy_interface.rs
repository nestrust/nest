//! Port path for upstream `packages/common/interfaces/hooks/on-destroy.interface`.

pub trait OnModuleDestroy {
    fn on_module_destroy(&mut self) {}
}
