//! Port path for upstream `packages/platform-express/multer/interfaces/multer-options.interface.ts`.

use crate::platform_axum::adapters::UploadStorage;
use crate::platform_axum::multer::interfaces::MultipartFormMetadata;
use crate::platform_axum::multer::multer::MulterError;
use crate::platform_axum::multer::multer::multer_constants::{
    MULTER_LIMIT_FIELD_COUNT, MULTER_LIMIT_FIELD_KEY, MULTER_LIMIT_FIELD_VALUE,
    MULTER_LIMIT_FILE_COUNT, MULTER_LIMIT_FILE_SIZE, MULTER_LIMIT_PART_COUNT,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MulterOptions {
    pub dest: Option<String>,
    pub storage: Option<UploadStorage>,
    pub limits: Option<MulterLimits>,
    pub preserve_path: Option<bool>,
    pub def_param_charset: Option<String>,
    pub file_filter: Option<MulterFileFilterPolicy>,
}

impl MulterOptions {
    pub fn merge_module_and_local(module: &Self, local: &Self) -> Self {
        Self {
            dest: local.dest.clone().or_else(|| module.dest.clone()),
            storage: local.storage.clone().or_else(|| module.storage.clone()),
            limits: local.limits.clone().or_else(|| module.limits.clone()),
            preserve_path: local.preserve_path.or(module.preserve_path),
            def_param_charset: local
                .def_param_charset
                .clone()
                .or_else(|| module.def_param_charset.clone()),
            file_filter: local
                .file_filter
                .clone()
                .or_else(|| module.file_filter.clone()),
        }
    }

    pub(crate) fn validate_limits(&self, form: &MultipartFormMetadata) -> Result<(), MulterError> {
        let Some(limits) = &self.limits else {
            return Ok(());
        };

        if let Some(limit) = limits.field_name_size {
            for field in &form.fields {
                if field.name.len() > limit {
                    return Err(MulterError::new(MULTER_LIMIT_FIELD_KEY).with_field(&field.name));
                }
            }
            for file in &form.files {
                if file.field_name.len() > limit {
                    return Err(
                        MulterError::new(MULTER_LIMIT_FIELD_KEY).with_field(&file.field_name)
                    );
                }
            }
        }

        if let Some(limit) = limits.field_size
            && let Some(field) = form
                .fields
                .iter()
                .find(|field| field.value_size_bytes > limit)
        {
            return Err(MulterError::new(MULTER_LIMIT_FIELD_VALUE).with_field(&field.name));
        }

        if let Some(limit) = limits.fields
            && form.fields.len() > limit
        {
            return Err(MulterError::new(MULTER_LIMIT_FIELD_COUNT));
        }

        if let Some(limit) = limits.file_size
            && let Some(file) = form.files.iter().find(|file| file.size_bytes > limit)
        {
            return Err(MulterError::new(MULTER_LIMIT_FILE_SIZE).with_field(&file.field_name));
        }

        if let Some(limit) = limits.files
            && form.files.len() > limit
        {
            return Err(MulterError::new(MULTER_LIMIT_FILE_COUNT));
        }

        if let Some(limit) = limits.parts
            && form.fields.len() + form.files.len() > limit
        {
            return Err(MulterError::new(MULTER_LIMIT_PART_COUNT));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MulterLimits {
    pub field_name_size: Option<usize>,
    pub field_size: Option<usize>,
    pub fields: Option<usize>,
    pub file_size: Option<usize>,
    pub files: Option<usize>,
    pub parts: Option<usize>,
    pub header_pairs: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MulterFileFilterPolicy {
    AcceptAll,
    /// Models a multer `fileFilter` callback of `callback(null, false)`.
    RejectFields(Vec<String>),
    /// Models a multer `fileFilter` callback of `callback(error, false)`.
    ErrorFields(Vec<String>),
    AcceptFields(Vec<String>),
    ErrorUnlessFields(Vec<String>),
}
