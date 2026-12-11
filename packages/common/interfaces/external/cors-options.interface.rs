pub use crate::contracts::cors_options::CorsOptions;
pub use crate::contracts::cors_options::CorsOrigins as CustomOrigin;
pub type CorsOptionsDelegate =
    std::sync::Arc<dyn Fn(&crate::HttpRequest) -> Result<CorsOptions, String> + Send + Sync>;
