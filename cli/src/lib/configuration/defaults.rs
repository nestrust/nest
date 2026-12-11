//! Upstream source: `../nest-cli/lib/configuration/defaults.ts`.

pub type Configuration = super::Configuration;

pub const DEFAULT_LANGUAGE: &str = super::DEFAULT_LANGUAGE;
pub const DEFAULT_SOURCE_ROOT: &str = super::DEFAULT_SOURCE_ROOT;
pub const DEFAULT_COLLECTION: &str = super::DEFAULT_COLLECTION;
pub const DEFAULT_ENTRY_FILE: &str = super::DEFAULT_ENTRY_FILE;
pub const DEFAULT_EXEC: &str = super::DEFAULT_EXEC;
pub const DEFAULT_TSCONFIG_FILENAME: &str = super::DEFAULT_TSCONFIG_FILENAME;
pub const DEFAULT_WEBPACK_CONFIG_FILENAME: &str = super::DEFAULT_WEBPACK_CONFIG_FILENAME;
pub const DEFAULT_OUT_DIR: &str = super::DEFAULT_OUT_DIR;

pub const DEFAULT_GIT_IGNORE: &str = crate::actions::new_action::DEFAULT_GIT_IGNORE;

pub fn default_configuration() -> Configuration {
    Configuration::default()
}
