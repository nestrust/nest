use std::fmt;
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestMethod {
    GET = 0,
    POST,
    PUT,
    DELETE,
    PATCH,
    ALL,
    OPTIONS,
    HEAD,
    SEARCH,
    PROPFIND,
    PROPPATCH,
    MKCOL,
    COPY,
    MOVE,
    LOCK,
    UNLOCK,
    QUERY,
}
impl RequestMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GET => "GET",
            Self::POST => "POST",
            Self::PUT => "PUT",
            Self::DELETE => "DELETE",
            Self::PATCH => "PATCH",
            Self::ALL => "ALL",
            Self::OPTIONS => "OPTIONS",
            Self::HEAD => "HEAD",
            Self::SEARCH => "SEARCH",
            Self::PROPFIND => "PROPFIND",
            Self::PROPPATCH => "PROPPATCH",
            Self::MKCOL => "MKCOL",
            Self::COPY => "COPY",
            Self::MOVE => "MOVE",
            Self::LOCK => "LOCK",
            Self::UNLOCK => "UNLOCK",
            Self::QUERY => "QUERY",
        }
    }
}
impl fmt::Display for RequestMethod {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
