pub use nest_common::enums::route_paramtypes::RouteParamtypes;
#[derive(Default)]
pub struct ParamsTokenFactory;
impl ParamsTokenFactory {
    pub fn exchangeEnumForString(&self, kind: RouteParamtypes) -> &'static str {
        match kind {
            RouteParamtypes::Body => "body",
            RouteParamtypes::Param => "param",
            RouteParamtypes::Query => "query",
            _ => "custom",
        }
    }
}
