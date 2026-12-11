//! Source: nestjs-upstream/packages/core/helpers/external-proxy.ts.

use crate::core::helpers::{ContextType, ExecutionContextHost};

pub struct ExternalErrorProxy;

impl ExternalErrorProxy {
    /// Port of upstream `helpers/external-proxy.ts#createProxy`.
    pub fn create_proxy<TCallback, THandler, TResult>(
        &self,
        target_callback: TCallback,
        mut exceptions_handler: THandler,
        context_type: Option<ContextType>,
    ) -> impl FnMut(Vec<String>) -> TResult
    where
        TCallback: Fn(&[String]) -> Result<TResult, String>,
        THandler: FnMut(String, ExecutionContextHost) -> TResult,
    {
        move |args| match target_callback(&args) {
            Ok(result) => result,
            Err(error) => {
                let mut host = ExecutionContextHost::new(args);
                if let Some(context_type) = context_type {
                    host.set_context_type(context_type);
                }
                exceptions_handler(error, host)
            }
        }
    }
}
