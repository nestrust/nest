//! Port path for upstream `packages/platform-express/multer/interceptors/files.interceptor.ts`.

use super::{MulterInterceptorPlan, MulterUploadMode};
use crate::platform_axum::multer::interfaces::MulterOptions;

impl MulterInterceptorPlan {
    pub fn files_interceptor(
        field_name: impl Into<String>,
        max_count: Option<usize>,
        module_options: &MulterOptions,
        local_options: &MulterOptions,
    ) -> Self {
        Self::new(
            "FilesInterceptor",
            MulterUploadMode::Array {
                field_name: field_name.into(),
                max_count,
            },
            module_options,
            local_options,
        )
    }
}
