//! Terminal output, prompts, banners, and error presentation.

pub mod banner;
pub mod emojis;
pub mod errors;
pub mod messages;
pub mod prefixes;

pub use banner::BANNER;
pub use emojis::EMOJIS;
pub use errors::{CLI_ERRORS, missing_rust_config, wrong_plugin};
pub use messages::{
    DRY_RUN_MODE, GIT_INITIALIZATION_ERROR, LIBRARY_INSTALLATION_FAILED_NO_LIBRARY,
    LIBRARY_INSTALLATION_STARTS, LIBRARY_PROJECT_SELECTION_QUESTION, PROJECT_NAME_QUESTION,
    PROJECT_SELECTION_QUESTION, change_dir_command, get_started_information,
    library_installation_failed_bad_package, nest_information_package_manager_failed,
    nest_information_package_warning_failed, package_manager_installation_failed,
    package_manager_installation_in_progress, package_manager_installation_succeed,
    package_manager_production_installation_in_progress, package_manager_question,
    package_manager_update_in_progress, package_manager_upgrade_in_progress,
    project_information_start, runner_execution_error, start_command,
};
pub use prefixes::{ERROR_PREFIX, INFO_PREFIX};
