use super::IFile;
pub struct FileValidatorContext<'a, T> {
    pub file: Option<&'a IFile>,
    pub config: &'a T,
}
pub type FileErrorMessage<T> =
    std::sync::Arc<dyn Fn(FileValidatorContext<'_, T>) -> String + Send + Sync>;
