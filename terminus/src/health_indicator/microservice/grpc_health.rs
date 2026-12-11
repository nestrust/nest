use std::collections::HashMap;
use std::future::Future;

use serde_json::json;

use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};
use crate::utils::{TimeoutError as PromiseTimeoutError, promiseTimeout};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServingStatus {
    UNKNOWN = 0,
    SERVING = 1,
    NOT_SERVING = 2,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthCheckRequest {
    pub service: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HealthCheckResponse {
    pub status: ServingStatus,
}

pub trait GRPCHealthService {
    fn check(
        &self,
        data: HealthCheckRequest,
    ) -> impl Future<Output = Result<HealthCheckResponse, String>> + Send;
}

pub type HealthServiceCheck = fn(HealthCheckResponse) -> bool;

#[derive(Clone, Debug)]
pub struct CheckGRPCServiceOptions {
    pub timeout: Option<u64>,
    pub healthServiceName: Option<String>,
    pub healthServiceCheck: Option<HealthServiceCheck>,
}

impl Default for CheckGRPCServiceOptions {
    fn default() -> Self {
        Self {
            timeout: Some(1000),
            healthServiceName: Some("Health".to_string()),
            healthServiceCheck: Some(|response| response.status == ServingStatus::SERVING),
        }
    }
}

#[derive(Clone, Default)]
pub struct GRPCHealthIndicator {
    pub healthIndicatorService: HealthIndicatorService,
    pub openChannels: HashMap<String, String>,
}

impl GRPCHealthIndicator {
    pub fn new() -> Self {
        Self {
            healthIndicatorService: HealthIndicatorService::new(),
            openChannels: HashMap::new(),
        }
    }

    pub fn getHealthService(&self, service: &str) -> Option<&String> {
        self.openChannels.get(service)
    }

    pub async fn checkService<S: GRPCHealthService>(
        &self,
        key: impl Into<String>,
        service: impl Into<String>,
        healthService: &S,
        options: CheckGRPCServiceOptions,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let settings = CheckGRPCServiceOptions {
            timeout: options.timeout.or(Some(1000)),
            healthServiceName: options.healthServiceName.or(Some("Health".to_string())),
            healthServiceCheck: options
                .healthServiceCheck
                .or(Some(|response| response.status == ServingStatus::SERVING)),
        };
        let service = service.into();
        let timeout = settings.timeout.unwrap_or(1000);

        let response = match promiseTimeout(
            timeout,
            healthService.check(HealthCheckRequest {
                service: service.clone(),
            }),
        )
        .await
        {
            Ok(Ok(response)) => response,
            Ok(Err(message)) => return check.down(message),
            Err(PromiseTimeoutError) => {
                return check.down(format!("timeout of {timeout}ms exceeded"));
            }
        };

        let status_name = match response.status {
            ServingStatus::UNKNOWN => "UNKNOWN",
            ServingStatus::SERVING => "SERVING",
            ServingStatus::NOT_SERVING => "NOT_SERVING",
        };

        let data = json!({
            "statusCode": response.status as i32,
            "servingStatus": status_name,
        });

        if (settings.healthServiceCheck.unwrap())(response) {
            check.up(data)
        } else {
            check.down(data)
        }
    }
}
