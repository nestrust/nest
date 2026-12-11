//! Source: nestjs-upstream/packages/core/router/router-exception-filters.ts.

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
