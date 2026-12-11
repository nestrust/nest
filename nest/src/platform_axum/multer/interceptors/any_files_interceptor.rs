//! Port path for upstream `packages/platform-express/multer/interceptors/any-files.interceptor.ts`.

use super::{MulterInterceptorPlan, MulterUploadMode};
use crate::platform_axum::multer::interfaces::MulterOptions;

impl MulterInterceptorPlan {
    pub fn any_files_interceptor(
        module_options: &MulterOptions,
        local_options: &MulterOptions,
    ) -> Self {
        Self::new(
            "AnyFilesInterceptor",
            MulterUploadMode::Any,
            module_options,
            local_options,
        )
    }
}
