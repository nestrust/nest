//! Port path for upstream `packages/common/interfaces/http/raw-body-request.interface`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawBodyRequest {
    pub raw_body: Option<Vec<u8>>,
}
