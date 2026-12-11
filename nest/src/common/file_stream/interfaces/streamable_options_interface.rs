//! Port path for upstream `packages/common/file-stream/interfaces/streamable-options.interface`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamableFileOptions {
    pub content_type: Option<String>,
    pub disposition: Option<String>,
    pub length: Option<u64>,
}

impl StreamableFileOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    pub fn with_disposition(mut self, disposition: impl Into<String>) -> Self {
        self.disposition = Some(disposition.into());
        self
    }

    pub fn with_length(mut self, length: u64) -> Self {
        self.length = Some(length);
        self
    }
}
