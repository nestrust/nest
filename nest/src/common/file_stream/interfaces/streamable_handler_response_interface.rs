//! Port path for upstream `packages/common/file-stream/interfaces/streamable-handler-response.interface`.

pub trait StreamableHandlerResponse {
    fn set_header(&mut self, name: &str, value: &str);
    fn end(&mut self, body: &[u8]);
}
