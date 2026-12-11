//! Source: nestjs-upstream/packages/common/pipes/file/parse-file.pipe.ts.

use super::{
    FileValidator, IFile, ParseFileExceptionFactory, ParseFileOptions, ParseFilePipeError,
};
use std::sync::Arc;

pub enum FileUploadValue {
    File(IFile),
    Files(Vec<IFile>),
    FileFields(Vec<(String, Vec<IFile>)>),
}

impl FileUploadValue {
    fn is_empty_like_upstream(&self) -> bool {
        match self {
            Self::File(_) => false,
            Self::Files(files) => files.is_empty(),
            Self::FileFields(fields) => fields.is_empty(),
        }
    }

    fn for_each_file(
        &self,
        mut validate: impl FnMut(&IFile) -> Result<(), ParseFilePipeError>,
    ) -> Result<(), ParseFilePipeError> {
        match self {
            Self::File(file) => validate(file),
            Self::Files(files) => {
                for file in files {
                    validate(file)?;
                }
                Ok(())
            }
            Self::FileFields(fields) => {
                for (_, files) in fields {
                    for file in files {
                        validate(file)?;
                    }
                }
                Ok(())
            }
        }
    }
}

pub struct ParseFilePipe {
    exception_factory: ParseFileExceptionFactory,
    validators: Vec<Arc<dyn FileValidator>>,
    file_is_required: bool,
}

impl ParseFilePipe {
    pub fn new(options: ParseFileOptions) -> Self {
        let error_http_status_code = options.error_http_status_code;
        let exception_factory = options.exception_factory.unwrap_or_else(|| {
            Arc::new(move |message| ParseFilePipeError {
                status_code: error_http_status_code,
                message,
            })
        });

        Self {
            exception_factory,
            validators: options.validators,
            file_is_required: options.file_is_required.unwrap_or(true),
        }
    }

    pub fn transform<'a>(
        &self,
        value: Option<&'a FileUploadValue>,
    ) -> Result<Option<&'a FileUploadValue>, ParseFilePipeError> {
        let there_are_no_files = value.is_none_or(FileUploadValue::is_empty_like_upstream);

        if there_are_no_files && self.file_is_required {
            return Err((self.exception_factory)("File is required".to_owned()));
        }

        if !there_are_no_files
            && !self.validators.is_empty()
            && let Some(value) = value
        {
            self.validate_files_or_file(value)?;
        }

        Ok(value)
    }

    pub fn validate<'a>(&self, file: &'a IFile) -> Result<&'a IFile, ParseFilePipeError> {
        for validator in &self.validators {
            self.validate_or_throw(file, validator.as_ref())?;
        }
        Ok(file)
    }

    pub fn get_validators(&self) -> &[Arc<dyn FileValidator>] {
        &self.validators
    }

    fn validate_files_or_file(&self, value: &FileUploadValue) -> Result<(), ParseFilePipeError> {
        value.for_each_file(|file| self.validate(file).map(|_| ()))
    }

    fn validate_or_throw(
        &self,
        file: &IFile,
        validator: &dyn FileValidator,
    ) -> Result<(), ParseFilePipeError> {
        if validator.is_valid(Some(file)) {
            Ok(())
        } else {
            Err((self.exception_factory)(
                validator.build_error_message(Some(file)),
            ))
        }
    }
}

impl Default for ParseFilePipe {
    fn default() -> Self {
        Self::new(ParseFileOptions::default())
    }
}
