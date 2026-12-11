use crate::pipes::params_token_factory::{ParamsTokenFactory, RouteParamtypes};
#[test]
fn maps_body_query_param_and_custom() {
    let f = ParamsTokenFactory;
    assert_eq!(f.exchangeEnumForString(RouteParamtypes::Body), "body");
    assert_eq!(f.exchangeEnumForString(RouteParamtypes::Query), "query");
    assert_eq!(f.exchangeEnumForString(RouteParamtypes::Param), "param");
    assert_eq!(f.exchangeEnumForString(RouteParamtypes::File), "custom");
}
