#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CorsOrigins {
    Any,
    AllowList(Vec<String>),
}
#[derive(Clone, Debug)]
pub struct CorsOptions {
    pub origins: CorsOrigins,
    pub methods: Vec<String>,
    /// None reflects the requested preflight header names, not header values.
    pub allowedHeaders: Option<Vec<String>>,
    pub exposedHeaders: Vec<String>,
    pub credentials: bool,
    pub maxAge: Option<u64>,
    pub preflightContinue: bool,
    pub optionsSuccessStatus: u16,
}
impl Default for CorsOptions {
    fn default() -> Self {
        Self {
            origins: CorsOrigins::Any,
            methods: ["GET", "HEAD", "PUT", "PATCH", "POST", "DELETE"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            allowedHeaders: None,
            exposedHeaders: vec![],
            credentials: false,
            maxAge: None,
            preflightContinue: false,
            optionsSuccessStatus: 204,
        }
    }
}
