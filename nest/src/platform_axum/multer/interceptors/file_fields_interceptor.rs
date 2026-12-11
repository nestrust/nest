//! Port path for upstream `packages/platform-express/multer/interceptors/file-fields.interceptor.ts`.

use super::{MulterField, MulterInterceptorPlan, MulterUploadMode};
use crate::platform_axum::multer::interfaces::MulterOptions;

impl MulterInterceptorPlan {
    pub fn file_fields_interceptor(
        upload_fields: Vec<MulterField>,
        module_options: &MulterOptions,
        local_options: &MulterOptions,
    ) -> Self {
        Self::new(
            "FileFieldsInterceptor",
            MulterUploadMode::Fields(upload_fields),
            module_options,
            local_options,
        )
    }
}
