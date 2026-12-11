use crate::core::metadata::{ControllerMetadata, InjectionToken};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Controller {
    pub path: Option<String>,
    pub host: Option<String>,
    pub version: Option<String>,
}

impl Controller {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: Some(path.into()),
            host: None,
            version: None,
        }
    }

    pub fn root() -> Self {
        Self {
            path: None,
            host: None,
            version: None,
        }
    }

    pub fn with_host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }

    pub fn metadata_for(self, token: InjectionToken) -> ControllerMetadata {
        let mut metadata = ControllerMetadata::new(token, self.path.unwrap_or_default());
        metadata.host = self.host;
        metadata.version = self.version;
        metadata
    }
}
