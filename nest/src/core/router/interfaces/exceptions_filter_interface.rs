//! Source: nestjs-upstream/packages/core/router/interfaces/exceptions-filter.interface.ts.

/// Rust analogue of upstream `router/interfaces/exceptions-filter.interface.ts`.
pub trait ExceptionsFilter {
    type Handler;

    fn create(
        &self,
        instance: &str,
        callback: &str,
        module: &str,
        context_id: Option<crate::core::injector::ContextId>,
        inquirer_id: Option<&str>,
    ) -> Self::Handler;
}
