use super::IFile;
use std::{future::Future, pin::Pin};
pub type FileValidationFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;
pub trait FileValidator: Send + Sync {
    fn validate<'a>(&'a self, file: &'a mut IFile) -> FileValidationFuture<'a>;
}
