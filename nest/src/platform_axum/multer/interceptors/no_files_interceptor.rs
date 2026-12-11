//! Port path for upstream `packages/platform-express/multer/interceptors/no-files.interceptor.ts`.

use super::{MulterInterceptorPlan, MulterUploadMode};
use crate::platform_axum::multer::interfaces::MulterOptions;

impl MulterInterceptorPlan {
    pub fn no_files_interceptor(
        module_options: &MulterOptions,
        local_options: &MulterOptions,
    ) -> Self {
        Self::new(
            "NoFilesInterceptor",
            MulterUploadMode::None,
            module_options,
            local_options,
        )
    }
}
