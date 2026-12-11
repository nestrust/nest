//! Port path for upstream `packages/platform-express/multer/interceptors/file.interceptor.ts`.

use super::{MulterInterceptorPlan, MulterUploadMode};
use crate::platform_axum::multer::interfaces::MulterOptions;

impl MulterInterceptorPlan {
    pub fn file_interceptor(
        field_name: impl Into<String>,
        module_options: &MulterOptions,
        local_options: &MulterOptions,
    ) -> Self {
        Self::new(
            "FileInterceptor",
            MulterUploadMode::Single {
                field_name: field_name.into(),
            },
            module_options,
            local_options,
        )
    }
}
