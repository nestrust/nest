#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteInfo {
    pub path: String,
    pub method: Option<String>,
    /// None = no version restriction; Some([None]) = explicitly version-neutral.
    pub version: Option<Vec<Option<String>>>,
}
impl RouteInfo {
    pub fn new(path: impl Into<String>, method: Option<&str>) -> Self {
        Self {
            path: path.into(),
            method: method.map(str::to_ascii_uppercase),
            version: None,
        }
    }
    pub fn withVersion(mut self, version: Vec<Option<String>>) -> Self {
        self.version = Some(version);
        self
    }
}
