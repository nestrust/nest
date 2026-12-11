//! Source: nestjs-upstream/packages/common/pipes/file/file-validator-context.interface.ts.

use super::IFile;

pub struct FileValidatorContext<C> {
    pub file: Option<IFile>,
    pub config: C,
}
