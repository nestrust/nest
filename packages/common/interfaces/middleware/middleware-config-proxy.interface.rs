use super::RouteInfo;
pub trait MiddlewareConfigProxy: Sized {
    type Result;
    fn exclude(self, routes: Vec<RouteInfo>) -> Self;
    fn forRoutes(self, routes: Vec<RouteInfo>) -> Result<Self::Result, String>;
}
