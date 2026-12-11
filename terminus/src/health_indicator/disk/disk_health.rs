use crate::errors::STORAGE_EXCEEDED;
use crate::health_indicator::disk::{CheckDiskSpace, DiskHealthIndicatorOptions};
use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};

pub struct DiskHealthIndicator {
    pub checkDiskSpace: Box<dyn CheckDiskSpace>,
    pub healthIndicatorService: HealthIndicatorService,
}

impl DiskHealthIndicator {
    pub fn new(checkDiskSpace: Box<dyn CheckDiskSpace>) -> Self {
        Self {
            checkDiskSpace,
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    pub async fn checkStorage(
        &self,
        key: impl Into<String>,
        options: DiskHealthIndicatorOptions,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let disk = match self.checkDiskSpace.check_disk_space(options.path()) {
            Ok(disk) => disk,
            Err(message) => return check.down(message),
        };
        let used = disk.size.saturating_sub(disk.free);

        if disk.size == 0 {
            return check.down(STORAGE_EXCEEDED("disk storage"));
        }

        let isHealthy = match options {
            DiskHealthIndicatorOptions::Threshold { threshold, .. } => threshold >= used,
            DiskHealthIndicatorOptions::ThresholdPercent {
                thresholdPercent, ..
            } => thresholdPercent >= used as f64 / disk.size as f64,
        };

        if isHealthy {
            check.up(())
        } else {
            check.down(STORAGE_EXCEEDED("disk storage"))
        }
    }
}
