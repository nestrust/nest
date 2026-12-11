//! Port path for upstream `packages/platform-express/multer/interfaces/files-upload-module.interface.ts`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MultipartFormMetadata {
    pub fields: Vec<MultipartFieldMetadata>,
    pub files: Vec<UploadedFileMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultipartFieldMetadata {
    pub name: String,
    pub value_size_bytes: usize,
}

impl MultipartFieldMetadata {
    pub fn new(name: impl Into<String>, value_size_bytes: usize) -> Self {
        Self {
            name: name.into(),
            value_size_bytes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedFileMetadata {
    pub field_name: String,
    pub original_name: String,
    pub encoding: String,
    pub mime_type: String,
    pub size_bytes: usize,
    pub storage: UploadedFileStorageMetadata,
}

impl UploadedFileMetadata {
    pub fn memory(
        field_name: impl Into<String>,
        original_name: impl Into<String>,
        mime_type: impl Into<String>,
        size_bytes: usize,
    ) -> Self {
        Self {
            field_name: field_name.into(),
            original_name: original_name.into(),
            encoding: "7bit".to_owned(),
            mime_type: mime_type.into(),
            size_bytes,
            storage: UploadedFileStorageMetadata::Memory {
                buffer_len: size_bytes,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadedFileStorageMetadata {
    Memory {
        buffer_len: usize,
    },
    Disk {
        destination: String,
        filename: String,
        path: String,
    },
}
