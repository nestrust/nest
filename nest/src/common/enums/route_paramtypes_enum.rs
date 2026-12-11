//! Source: nestjs-upstream/packages/common/enums/route-paramtypes.enum.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RouteParamtypes {
    Request = 0,
    Response = 1,
    Next = 2,
    Body = 3,
    Query = 4,
    Param = 5,
    Headers = 6,
    Session = 7,
    File = 8,
    Files = 9,
    Host = 10,
    Ip = 11,
    RawBody = 12,
    Ack = 13,
}

impl RouteParamtypes {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}
