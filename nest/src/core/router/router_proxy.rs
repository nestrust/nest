//! Source: nestjs-upstream/packages/core/router/router-proxy.ts.

use std::fmt;

use crate::core::helpers::ExecutionContextHost;
use crate::core::router::{RouteRequest, RouterResponse};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterProxyError {
    pub error: String,
    pub handler: Option<String>,
}

impl fmt::Display for RouterProxyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)
    }
}

impl std::error::Error for RouterProxyError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouterProxy;

impl RouterProxy {
    /// Port of `packages/core/router/router-proxy.ts#createProxy`.
    pub fn create_proxy<TCallback, THandler>(
        &self,
        target_callback: TCallback,
        mut exceptions_handler: THandler,
    ) -> impl FnMut(&RouteRequest, &mut RouterResponse, &mut dyn FnMut()) -> Result<(), RouterProxyError>
    where
        TCallback: Fn(&RouteRequest, &mut RouterResponse, &mut dyn FnMut()) -> Result<(), String>,
        THandler: FnMut(String, ExecutionContextHost),
    {
        move |req, res, next| match target_callback(req, res, next) {
            Ok(()) => Ok(()),
            Err(error) => {
                let host = ExecutionContextHost::new(vec![
                    "req".to_owned(),
                    "res".to_owned(),
                    "next".to_owned(),
                ]);
                exceptions_handler(error.clone(), host);
                Ok(())
            }
        }
    }

    /// Port of `RouterProxy.createExceptionLayerProxy`.
    pub fn create_exception_layer_proxy<TCallback, THandler>(
        &self,
        target_callback: TCallback,
        mut exceptions_handler: THandler,
    ) -> impl FnMut(
        String,
        &RouteRequest,
        &mut RouterResponse,
        &mut dyn FnMut(),
    ) -> Result<(), RouterProxyError>
    where
        TCallback:
            Fn(String, &RouteRequest, &mut RouterResponse, &mut dyn FnMut()) -> Result<(), String>,
        THandler: FnMut(String, ExecutionContextHost),
    {
        move |err, req, res, next| match target_callback(err, req, res, next) {
            Ok(()) => Ok(()),
            Err(error) => {
                let host = ExecutionContextHost::new(vec![
                    "req".to_owned(),
                    "res".to_owned(),
                    "next".to_owned(),
                ]);
                exceptions_handler(error.clone(), host);
                Ok(())
            }
        }
    }
}
