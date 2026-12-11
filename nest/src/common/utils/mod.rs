//! Utilities from upstream `packages/common/utils`.

pub mod assign_custom_metadata_util;
pub mod cli_colors_util;
pub mod extend_metadata_util;
pub mod forward_ref_util;
pub mod http_error_by_code_util;
pub mod load_package_util;
pub mod merge_with_values_util;
pub mod random_string_generator_util;
pub mod select_exception_filter_metadata_util;
pub mod shared_utils;
pub mod validate_each_util;
pub mod validate_module_keys_util;

pub use assign_custom_metadata_util::assign_custom_parameter_metadata;
pub use cli_colors_util::{
    CLC, CliColors, ColorTextFn, clc, is_color_allowed, is_color_allowed_with_no_color, yellow,
};
pub use extend_metadata_util::{extend_array_metadata, extend_array_metadata_for_target};
pub use forward_ref_util::{ForwardRef, forward_ref};
pub use http_error_by_code_util::{HTTP_ERROR_BY_CODE, HttpErrorByCodeEntry, http_error_by_code};
pub use load_package_util::{LoadPackageError, load_package, missing_required_dependency};
pub use merge_with_values_util::{MergedTypeMetadata, merge_with_values};
pub use random_string_generator_util::random_string_generator;
pub use select_exception_filter_metadata_util::{
    ExceptionFilterMetadata, select_exception_filter_metadata,
};
pub use shared_utils::{
    IsEmptyInput, SharedValue, add_leading_slash, is_constructor, is_empty, is_function, is_nil,
    is_number, is_object, is_plain_object, is_string, is_symbol, is_undefined, normalize_path,
    strip_end_slash,
};
pub use validate_each_util::{InvalidDecoratorItemException, validate_each};
pub use validate_module_keys_util::{
    InvalidModuleConfigError, MODULE_METADATA_KEYS, validate_module_keys,
};
