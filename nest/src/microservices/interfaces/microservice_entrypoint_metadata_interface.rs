//! Port of upstream `interfaces/microservice-entrypoint-metadata.interface.ts`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MicroserviceEntrypointMetadata {
    pub transport: Option<String>,
    pub options: Vec<String>,
}
