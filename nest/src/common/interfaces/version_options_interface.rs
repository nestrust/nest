//! Port path for upstream `packages/common/interfaces/version-options.interface`.

use crate::common::enums::VersionType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionValue {
    Neutral,
    Single(String),
    Many(Vec<VersionValue>),
}

impl From<&str> for VersionValue {
    fn from(value: &str) -> Self {
        Self::Single(value.to_owned())
    }
}

impl From<String> for VersionValue {
    fn from(value: String) -> Self {
        Self::Single(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersioningOptions {
    Uri {
        prefix: Option<String>,
        default_version: Option<VersionValue>,
    },
    Header {
        header: String,
        default_version: Option<VersionValue>,
    },
    MediaType {
        key: String,
        default_version: Option<VersionValue>,
    },
    Custom {
        extractor: String,
        default_version: Option<VersionValue>,
    },
}

impl VersioningOptions {
    pub fn default_version(&self) -> Option<&VersionValue> {
        match self {
            Self::Uri {
                default_version, ..
            }
            | Self::Header {
                default_version, ..
            }
            | Self::MediaType {
                default_version, ..
            }
            | Self::Custom {
                default_version, ..
            } => default_version.as_ref(),
        }
    }

    pub fn version_type(&self) -> VersionType {
        match self {
            Self::Uri { .. } => VersionType::Uri,
            Self::Header { .. } => VersionType::Header,
            Self::MediaType { .. } => VersionType::MediaType,
            Self::Custom { .. } => VersionType::Custom,
        }
    }
}
