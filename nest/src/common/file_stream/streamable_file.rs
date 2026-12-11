//! Port path for upstream `packages/common/file-stream/streamable-file`.

use super::interfaces::StreamableFileOptions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamableFile {
    bytes: Vec<u8>,
    pub options: StreamableFileOptions,
}

impl StreamableFile {
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        let bytes = bytes.into();
        let length = bytes.len() as u64;
        Self {
            bytes,
            options: StreamableFileOptions::new().with_length(length),
        }
    }

    pub fn with_options(bytes: impl Into<Vec<u8>>, options: StreamableFileOptions) -> Self {
        Self {
            bytes: bytes.into(),
            options,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub fn content_type(&self) -> Option<&str> {
        self.options.content_type.as_deref()
    }

    pub fn disposition(&self) -> Option<&str> {
        self.options.disposition.as_deref()
    }

    pub fn length(&self) -> Option<u64> {
        self.options.length
    }
}

impl Default for StreamableFile {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}
