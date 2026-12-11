#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HealthCheckOptions {
    pub no_cache: bool,
    pub swagger: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthCheck {
    pub options: HealthCheckOptions,
}

impl HealthCheck {
    pub fn new(options: HealthCheckOptions) -> Self {
        Self { options }
    }
}
