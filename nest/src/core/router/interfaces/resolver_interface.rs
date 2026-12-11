//! Source: nestjs-upstream/packages/core/router/interfaces/resolver.interface.ts.

/// Port of upstream `router/interfaces/resolver.interface.ts`.
pub trait Resolver {
    fn resolve(&mut self, instance: &str, base_path: &str);
    fn register_not_found_handler(&mut self);
    fn register_exception_handler(&mut self);
}
