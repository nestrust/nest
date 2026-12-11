use crate::{
    adapters::{HttpRequest, ResponseRef},
    injector::instance_wrapper::Instance,
    pipes::params_token_factory::RouteParamtypes,
    router::route_params_factory::{NextCallback, RouteParamsFactory},
};
use std::sync::Arc;
pub trait IRouteParamsFactory {
    fn exchangeKeyForValue(
        &self,
        key: RouteParamtypes,
        data: Option<&str>,
        req: &Arc<HttpRequest>,
        res: &ResponseRef,
        next: &NextCallback,
    ) -> Result<Instance, String>;
}
impl IRouteParamsFactory for RouteParamsFactory {
    fn exchangeKeyForValue(
        &self,
        key: RouteParamtypes,
        data: Option<&str>,
        req: &Arc<HttpRequest>,
        res: &ResponseRef,
        next: &NextCallback,
    ) -> Result<Instance, String> {
        self.exchangeKeyForValue(key, data, req, res, next)
    }
}
