//! Source: nestjs-upstream/packages/common/pipes/file/file-validator.interface.ts.

use super::IFile;

pub trait FileValidator: Send + Sync {
    fn is_valid(&self, file: Option<&IFile>) -> bool;
    fn build_error_message(&self, file: Option<&IFile>) -> String;
}
