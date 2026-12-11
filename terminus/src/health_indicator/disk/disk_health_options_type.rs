#[derive(Clone, Debug, PartialEq)]
pub enum DiskHealthIndicatorOptions {
    Threshold { path: String, threshold: u64 },
    ThresholdPercent { path: String, thresholdPercent: f64 },
}

pub type DiskOptionsWithThreshold = DiskHealthIndicatorOptions;
pub type DiskOptionsWithThresholdPercent = DiskHealthIndicatorOptions;

impl DiskHealthIndicatorOptions {
    pub fn path(&self) -> &str {
        match self {
            Self::Threshold { path, .. } | Self::ThresholdPercent { path, .. } => path,
        }
    }
}
