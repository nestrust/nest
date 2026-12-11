//! Source: nestjs-upstream/packages/core/router/interfaces/route-params-factory.interface.ts.

use crate::common::enums::RouteParamtypes;
use crate::core::router::{RouteParamValue, RouteRequest, RouteValue};

/// Port of upstream `router/interfaces/route-params-factory.interface.ts`.
pub trait IRouteParamsFactory {
    fn exchange_key_for_value(
        &self,
        key: RouteParamtypes,
        data: Option<&str>,
        req: &RouteRequest,
        res: RouteValue,
        next: RouteValue,
    ) -> Option<RouteParamValue>;
}
