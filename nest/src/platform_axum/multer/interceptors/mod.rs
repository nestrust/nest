//! Port path for upstream `packages/platform-express/multer/interceptors/index.ts`.

pub mod any_files_interceptor;
pub mod file_fields_interceptor;
pub mod file_interceptor;
pub mod files_interceptor;
pub mod no_files_interceptor;

use crate::common::exceptions::HttpException;
use crate::platform_axum::multer::interfaces::{
    MulterFileFilterPolicy, MulterOptions, MultipartFormMetadata, UploadedFileMetadata,
};
use crate::platform_axum::multer::multer::multer_constants::{
    MULTER_LIMIT_UNEXPECTED_FILE, MULTER_MISSING_FIELD_NAME,
};
use crate::platform_axum::multer::multer::{MulterError, transform_multer_error};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MulterInterceptorPlan {
    pub upstream_name: &'static str,
    pub mode: MulterUploadMode,
    pub options: MulterOptions,
}

impl MulterInterceptorPlan {
    fn new(
        upstream_name: &'static str,
        mode: MulterUploadMode,
        module_options: &MulterOptions,
        local_options: &MulterOptions,
    ) -> Self {
        Self {
            upstream_name,
            mode,
            options: MulterOptions::merge_module_and_local(module_options, local_options),
        }
    }

    pub fn validate_form(&self, form: &MultipartFormMetadata) -> Result<(), HttpException> {
        self.options
            .validate_limits(form)
            .map_err(transform_multer_error)?;
        self.validate_mode(form).map_err(transform_multer_error)?;
        self.validate_file_filter(form)
            .map_err(transform_multer_error)
    }

    pub fn accepted_form(
        &self,
        form: &MultipartFormMetadata,
    ) -> Result<MultipartFormMetadata, HttpException> {
        self.validate_form(form)?;
        let mut accepted = form.clone();

        match &self.options.file_filter {
            Some(MulterFileFilterPolicy::RejectFields(fields)) => accepted
                .files
                .retain(|file| !fields.iter().any(|field| field == &file.field_name)),
            Some(MulterFileFilterPolicy::AcceptFields(fields)) => accepted
                .files
                .retain(|file| fields.iter().any(|field| field == &file.field_name)),
            _ => {}
        }

        Ok(accepted)
    }

    fn validate_mode(&self, form: &MultipartFormMetadata) -> Result<(), MulterError> {
        for field in &form.fields {
            if field.name.is_empty() {
                return Err(MulterError::new(MULTER_MISSING_FIELD_NAME));
            }
        }
        for file in &form.files {
            if file.field_name.is_empty() {
                return Err(MulterError::new(MULTER_MISSING_FIELD_NAME));
            }
        }

        match &self.mode {
            MulterUploadMode::Single { field_name } => {
                let matching = count_files_for_field(&form.files, field_name);
                if matching > 1 {
                    return Err(
                        MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE).with_field(field_name)
                    );
                }
                reject_unexpected_files(&form.files, &[field_name.as_str()])
            }
            MulterUploadMode::Array {
                field_name,
                max_count,
            } => {
                let matching = count_files_for_field(&form.files, field_name);
                if max_count.is_some_and(|limit| matching > limit) {
                    return Err(
                        MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE).with_field(field_name)
                    );
                }
                reject_unexpected_files(&form.files, &[field_name.as_str()])
            }
            MulterUploadMode::Fields(fields) => {
                for (index, field) in fields.iter().enumerate() {
                    if fields[index + 1..]
                        .iter()
                        .any(|later| later.name == field.name)
                    {
                        continue;
                    }

                    let matching = count_files_for_field(&form.files, &field.name);
                    if field.max_count.is_some_and(|limit| matching > limit) {
                        return Err(
                            MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE).with_field(&field.name)
                        );
                    }
                }
                let allowed = fields
                    .iter()
                    .map(|field| field.name.as_str())
                    .collect::<Vec<_>>();
                reject_unexpected_files(&form.files, &allowed)
            }
            MulterUploadMode::Any => Ok(()),
            MulterUploadMode::None => {
                if let Some(file) = form.files.first() {
                    return Err(
                        MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE).with_field(&file.field_name)
                    );
                }
                Ok(())
            }
        }
    }

    fn validate_file_filter(&self, form: &MultipartFormMetadata) -> Result<(), MulterError> {
        match &self.options.file_filter {
            None | Some(MulterFileFilterPolicy::AcceptAll) => Ok(()),
            Some(MulterFileFilterPolicy::RejectFields(_))
            | Some(MulterFileFilterPolicy::AcceptFields(_)) => Ok(()),
            Some(MulterFileFilterPolicy::ErrorFields(fields)) => {
                for file in &form.files {
                    if fields.iter().any(|field| field == &file.field_name) {
                        return Err(MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE)
                            .with_field(&file.field_name));
                    }
                }
                Ok(())
            }
            Some(MulterFileFilterPolicy::ErrorUnlessFields(fields)) => {
                for file in &form.files {
                    if !fields.iter().any(|field| field == &file.field_name) {
                        return Err(MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE)
                            .with_field(&file.field_name));
                    }
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MulterUploadMode {
    Single {
        field_name: String,
    },
    Array {
        field_name: String,
        max_count: Option<usize>,
    },
    Fields(Vec<MulterField>),
    Any,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MulterField {
    pub name: String,
    pub max_count: Option<usize>,
}

impl MulterField {
    pub fn new(name: impl Into<String>, max_count: Option<usize>) -> Self {
        Self {
            name: name.into(),
            max_count,
        }
    }
}

fn count_files_for_field(files: &[UploadedFileMetadata], field_name: &str) -> usize {
    files
        .iter()
        .filter(|file| file.field_name == field_name)
        .count()
}

fn reject_unexpected_files(
    files: &[UploadedFileMetadata],
    allowed_fields: &[&str],
) -> Result<(), MulterError> {
    if let Some(file) = files
        .iter()
        .find(|file| !allowed_fields.contains(&file.field_name.as_str()))
    {
        return Err(MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE).with_field(&file.field_name));
    }
    Ok(())
}
