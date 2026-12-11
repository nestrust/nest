//! Source: nestjs-upstream/packages/common/pipes/file/interfaces/file.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IFile {
    pub mimetype: String,
    pub size: u64,
    pub buffer: Option<Vec<u8>>,
}

impl IFile {
    pub fn new(mimetype: impl Into<String>, size: u64) -> Self {
        Self {
            mimetype: mimetype.into(),
            size,
            buffer: None,
        }
    }

    pub fn with_buffer(mut self, buffer: impl Into<Vec<u8>>) -> Self {
        self.buffer = Some(buffer.into());
        self
    }
}
