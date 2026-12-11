use reqwest::Url;
use serde_json::{Value, json};

use crate::errors::AxiosError;
use crate::health_indicator::http::{AxiosRequestConfig, AxiosResponse};
use crate::health_indicator::{
    HealthIndicatorResult, HealthIndicatorService, HealthIndicatorSession,
};

#[derive(Default)]
pub struct HttpHealthIndicator {
    client: reqwest::Client,
    healthIndicatorService: HealthIndicatorService,
}

impl HttpHealthIndicator {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    fn generateHttpError(
        &self,
        check: HealthIndicatorSession,
        error: AxiosError,
    ) -> HealthIndicatorResult {
        let mut response = serde_json::Map::new();
        response.insert("message".to_string(), Value::String(error.message));
        if let Some(error_response) = error.response {
            response.insert("statusCode".to_string(), json!(error_response.status));
            response.insert(
                "statusText".to_string(),
                Value::String(error_response.statusText),
            );
        }
        check.down(response)
    }

    pub async fn pingCheck(
        &self,
        key: impl Into<String>,
        url: impl AsRef<str>,
        options: AxiosRequestConfig,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        match self.request(url.as_ref(), &options).await {
            Ok(_) => check.up(()),
            Err(error) => self.generateHttpError(check, error),
        }
    }

    pub async fn responseCheck<F>(
        &self,
        key: impl Into<String>,
        url: impl AsRef<str>,
        callback: F,
        options: AxiosRequestConfig,
    ) -> HealthIndicatorResult
    where
        F: Fn(AxiosResponse) -> bool,
    {
        let check = self.healthIndicatorService.check(key);
        match self.request(url.as_ref(), &options).await {
            Ok(response) => {
                if callback(response) {
                    check.up(())
                } else {
                    check.down(())
                }
            }
            Err(error) => self.generateHttpError(check, error),
        }
    }

    async fn request(
        &self,
        url: &str,
        options: &AxiosRequestConfig,
    ) -> Result<AxiosResponse, AxiosError> {
        let parsed = Url::parse(url).map_err(|err| AxiosError::new(err.to_string()))?;
        let mut request = self.client.get(parsed);
        if let Some(timeout) = options.timeout {
            request = request.timeout(std::time::Duration::from_millis(timeout));
        }
        for (name, value) in &options.headers {
            request = request.header(name, value);
        }

        let response = request
            .send()
            .await
            .map_err(|err| AxiosError::new(err.to_string()))?;
        let status = response.status();
        let statusText = status.canonical_reason().unwrap_or("").to_string();
        let data = response.json::<Value>().await.unwrap_or(Value::Null);

        if status.is_success() {
            Ok(AxiosResponse {
                data,
                status: status.as_u16(),
                statusText,
            })
        } else {
            let mut error = AxiosError::new(format!(
                "Request failed with status code {}",
                status.as_u16()
            ));
            error.response = Some(crate::errors::AxiosResponseError {
                status: status.as_u16(),
                statusText,
                data: Some(data),
            });
            Err(error)
        }
    }
}
