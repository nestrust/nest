//! Port path for upstream `packages/common/interfaces/features/paramtype.interface`.

use crate::common::enums::RouteParamtypes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamType {
    Request,
    Response,
    Next,
    Body,
    Query,
    Param,
    Headers,
    Session,
    File,
    Files,
    Host,
    Ip,
    RawBody,
    Ack,
    Custom,
}

impl From<RouteParamtypes> for ParamType {
    fn from(value: RouteParamtypes) -> Self {
        match value {
            RouteParamtypes::Request => Self::Request,
            RouteParamtypes::Response => Self::Response,
            RouteParamtypes::Next => Self::Next,
            RouteParamtypes::Body => Self::Body,
            RouteParamtypes::Query => Self::Query,
            RouteParamtypes::Param => Self::Param,
            RouteParamtypes::Headers => Self::Headers,
            RouteParamtypes::Session => Self::Session,
            RouteParamtypes::File => Self::File,
            RouteParamtypes::Files => Self::Files,
            RouteParamtypes::Host => Self::Host,
            RouteParamtypes::Ip => Self::Ip,
            RouteParamtypes::RawBody => Self::RawBody,
            RouteParamtypes::Ack => Self::Ack,
        }
    }
}
