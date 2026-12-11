use crate::application_config::VersioningOptions;
#[derive(Clone, Default)]
pub struct RoutePathMetadata {
    pub globalPrefix: String,
    pub modulePath: Vec<String>,
    pub ctrlPath: Vec<String>,
    pub methodPath: Vec<String>,
    /// None entry means VERSION_NEUTRAL.
    pub methodVersion: Option<Vec<Option<String>>>,
    pub controllerVersion: Option<Vec<Option<String>>>,
    pub versioningOptions: Option<VersioningOptions>,
    /// Native representation of URI prefix customization; None means "v".
    pub uriPrefix: Option<String>,
}
