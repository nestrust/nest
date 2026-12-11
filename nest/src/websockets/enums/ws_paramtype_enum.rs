//! Source: nestjs-upstream/packages/websockets/enums/ws-paramtype.enum.ts.

use crate::common::enums::RouteParamtypes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WsParamtype {
    Socket,
    Payload,
    Ack,
    Unknown(i16),
}

impl WsParamtype {
    pub const fn from_number(value: i16) -> Self {
        match value {
            value if value == RouteParamtypes::Request as i16 => Self::Socket,
            value if value == RouteParamtypes::Body as i16 => Self::Payload,
            value if value == RouteParamtypes::Ack as i16 => Self::Ack,
            value => Self::Unknown(value),
        }
    }

    pub const fn as_number(self) -> i16 {
        match self {
            Self::Socket => RouteParamtypes::Request as i16,
            Self::Payload => RouteParamtypes::Body as i16,
            Self::Ack => RouteParamtypes::Ack as i16,
            Self::Unknown(value) => value,
        }
    }
}
