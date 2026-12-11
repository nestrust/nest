use super::Middleware;
pub use crate::contracts::route_info::RouteInfo;
#[derive(Clone)]
pub struct MiddlewareConfiguration {
    pub middleware: Vec<Middleware>,
    pub forRoutes: Vec<RouteInfo>,
    pub exclude: Vec<RouteInfo>,
}
