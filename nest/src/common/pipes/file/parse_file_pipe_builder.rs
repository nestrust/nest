//! Source: nestjs-upstream/packages/common/pipes/file/parse-file-pipe.builder.ts.

use super::{
    FileTypeValidator, FileTypeValidatorOptions, FileValidator, MaxFileSizeValidator,
    MaxFileSizeValidatorOptions, ParseFileOptions, ParseFilePipe,
};
use std::sync::Arc;

#[derive(Default, Clone)]
pub struct ParseFilePipeBuilder {
    validators: Vec<Arc<dyn FileValidator>>,
}

impl ParseFilePipeBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_max_size_validator(self, options: MaxFileSizeValidatorOptions) -> Self {
        self.add_validator(MaxFileSizeValidator::new(options))
    }

    pub fn add_file_type_validator(self, options: FileTypeValidatorOptions) -> Self {
        self.add_validator(FileTypeValidator::new(options))
    }

    pub fn add_validator(mut self, validator: impl FileValidator + 'static) -> Self {
        self.validators.push(Arc::new(validator));
        self
    }

    pub fn build(&mut self, additional_options: ParseFileOptions) -> ParseFilePipe {
        let mut options = additional_options;
        options.validators = std::mem::take(&mut self.validators);
        ParseFilePipe::new(options)
    }
}
