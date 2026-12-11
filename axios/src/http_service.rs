//! Port map for upstream `lib/http.service.ts`.

use bytes::Bytes;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Client, Method, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::str::FromStr;
use std::time::Duration;
use thiserror::Error;

pub type AxiosHeaders = BTreeMap<String, String>;
pub type AxiosResult<T = Bytes> = Result<AxiosResponse<T>, AxiosError>;
pub type AxiosInstance = Client;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ResponseType {
    #[default]
    Json,
    Text,
    Bytes,
    Stream,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AxiosBody {
    Json(Value),
    Text(String),
    Bytes(Vec<u8>),
}

impl From<Value> for AxiosBody {
    fn from(value: Value) -> Self {
        Self::Json(value)
    }
}

impl From<String> for AxiosBody {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for AxiosBody {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<Vec<u8>> for AxiosBody {
    fn from(value: Vec<u8>) -> Self {
        Self::Bytes(value)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct AxiosRequestConfig {
    pub url: Option<String>,
    pub method: Option<String>,
    #[serde(rename = "baseURL", alias = "base_url")]
    pub base_url: Option<String>,
    pub headers: AxiosHeaders,
    pub params: BTreeMap<String, String>,
    pub data: Option<AxiosBody>,
    pub timeout_ms: Option<u64>,
    #[serde(rename = "responseType", alias = "response_type")]
    pub response_type: Option<ResponseType>,
}

impl AxiosRequestConfig {
    pub fn url(url: impl Into<String>) -> Self {
        Self {
            url: Some(url.into()),
            ..Self::default()
        }
    }

    pub fn method(mut self, method: impl Into<String>) -> Self {
        self.method = Some(method.into());
        self
    }

    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(name.into(), value.into());
        self
    }

    pub fn param(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.insert(name.into(), value.into());
        self
    }

    pub fn data(mut self, data: impl Into<AxiosBody>) -> Self {
        self.data = Some(data.into());
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout_ms = Some(timeout.as_millis().try_into().unwrap_or(u64::MAX));
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AxiosResponse<T = Bytes> {
    pub data: T,
    pub status: u16,
    pub status_text: String,
    pub headers: AxiosHeaders,
    pub config: AxiosRequestConfig,
    pub url: String,
}

#[derive(Debug, Error)]
pub enum AxiosError {
    #[error("missing request url")]
    MissingUrl,
    #[error("invalid method `{0}`")]
    InvalidMethod(String),
    #[error("invalid url `{0}`")]
    InvalidUrl(String),
    #[error("invalid header `{0}`")]
    InvalidHeader(String),
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Clone)]
pub struct HttpService {
    instance: AxiosInstance,
    defaults: AxiosRequestConfig,
}

impl Default for HttpService {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpService {
    pub fn new() -> Self {
        Self {
            instance: Client::new(),
            defaults: AxiosRequestConfig::default(),
        }
    }

    pub fn with_config(config: AxiosRequestConfig) -> Result<Self, AxiosError> {
        let mut builder = Client::builder();
        if let Some(timeout_ms) = config.timeout_ms {
            builder = builder.timeout(Duration::from_millis(timeout_ms));
        }
        Ok(Self {
            instance: builder.build()?,
            defaults: config,
        })
    }

    pub fn with_instance(instance: AxiosInstance) -> Self {
        Self {
            instance,
            defaults: AxiosRequestConfig::default(),
        }
    }

    pub async fn request(&self, config: AxiosRequestConfig) -> AxiosResult {
        self.makeObservable(config).await
    }

    pub async fn get(
        &self,
        url: impl Into<String>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_without_body("GET", url.into(), config).await
    }

    pub async fn delete(
        &self,
        url: impl Into<String>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_without_body("DELETE", url.into(), config).await
    }

    pub async fn head(
        &self,
        url: impl Into<String>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_without_body("HEAD", url.into(), config).await
    }

    pub async fn post(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_with_body("POST", url.into(), data, config)
            .await
    }

    pub async fn put(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_with_body("PUT", url.into(), data, config).await
    }

    pub async fn patch(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_with_body("PATCH", url.into(), data, config)
            .await
    }

    pub async fn postForm(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_with_body("POST", url.into(), data, config)
            .await
    }

    pub async fn post_form(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.postForm(url, data, config).await
    }

    pub async fn putForm(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_with_body("PUT", url.into(), data, config).await
    }

    pub async fn put_form(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.putForm(url, data, config).await
    }

    pub async fn patchForm(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.method_with_body("PATCH", url.into(), data, config)
            .await
    }

    pub async fn patch_form(
        &self,
        url: impl Into<String>,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        self.patchForm(url, data, config).await
    }

    pub fn axiosRef(&self) -> &AxiosInstance {
        &self.instance
    }

    pub fn axios_ref(&self) -> &AxiosInstance {
        self.axiosRef()
    }

    pub async fn request_json<T>(&self, config: AxiosRequestConfig) -> AxiosResult<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let response = self.makeObservable(config).await?;
        let data = serde_json::from_slice(&response.data)?;
        Ok(AxiosResponse {
            data,
            status: response.status,
            status_text: response.status_text,
            headers: response.headers,
            config: response.config,
            url: response.url,
        })
    }

    async fn method_without_body(
        &self,
        method: &str,
        url: String,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        let mut config = config.unwrap_or_default();
        config.url = Some(url);
        config.method = Some(method.to_string());
        self.makeObservable(config).await
    }

    async fn method_with_body(
        &self,
        method: &str,
        url: String,
        data: Option<AxiosBody>,
        config: Option<AxiosRequestConfig>,
    ) -> AxiosResult {
        let mut config = config.unwrap_or_default();
        config.url = Some(url);
        config.method = Some(method.to_string());
        config.data = data.or(config.data);
        self.makeObservable(config).await
    }

    async fn makeObservable(&self, config: AxiosRequestConfig) -> AxiosResult {
        self.make_observable(config).await
    }

    async fn make_observable(&self, config: AxiosRequestConfig) -> AxiosResult {
        let config = self.merge_config(config);
        let url = self.resolve_url(&config)?;
        let method_name = config.method.as_deref().unwrap_or("GET");
        let method = Method::from_bytes(method_name.as_bytes())
            .map_err(|_| AxiosError::InvalidMethod(method_name.to_string()))?;

        let mut request = self.instance.request(method, url.clone());
        if !config.headers.is_empty() {
            request = request.headers(to_header_map(&config.headers)?);
        }
        if !config.params.is_empty() {
            request = request.query(&config.params);
        }
        if let Some(timeout_ms) = config.timeout_ms {
            request = request.timeout(Duration::from_millis(timeout_ms));
        }
        if let Some(data) = &config.data {
            request = match data {
                AxiosBody::Json(value) => request.json(value),
                AxiosBody::Text(value) => request.body(value.clone()),
                AxiosBody::Bytes(value) => request.body(value.clone()),
            };
        }

        let response = request.send().await?;
        let status = response.status();
        let status_text = status.canonical_reason().unwrap_or_default().to_string();
        let url = response.url().to_string();
        let headers = from_header_map(response.headers());
        let data = response.bytes().await?;

        Ok(AxiosResponse {
            data,
            status: status.as_u16(),
            status_text,
            headers,
            config,
            url,
        })
    }

    fn merge_config(&self, mut config: AxiosRequestConfig) -> AxiosRequestConfig {
        if config.base_url.is_none() {
            config.base_url = self.defaults.base_url.clone();
        }
        if config.timeout_ms.is_none() {
            config.timeout_ms = self.defaults.timeout_ms;
        }
        if config.response_type.is_none() {
            config.response_type = self.defaults.response_type.clone();
        }
        for (name, value) in &self.defaults.headers {
            config
                .headers
                .entry(name.clone())
                .or_insert_with(|| value.clone());
        }
        for (name, value) in &self.defaults.params {
            config
                .params
                .entry(name.clone())
                .or_insert_with(|| value.clone());
        }
        config
    }

    fn resolve_url(&self, config: &AxiosRequestConfig) -> Result<Url, AxiosError> {
        let url = config.url.as_ref().ok_or(AxiosError::MissingUrl)?;
        if let Some(base_url) = &config.base_url {
            let base =
                Url::parse(base_url).map_err(|_| AxiosError::InvalidUrl(base_url.clone()))?;
            return base
                .join(url)
                .map_err(|_| AxiosError::InvalidUrl(url.clone()));
        }
        Url::parse(url).map_err(|_| AxiosError::InvalidUrl(url.clone()))
    }
}

fn to_header_map(headers: &AxiosHeaders) -> Result<HeaderMap, AxiosError> {
    let mut map = HeaderMap::new();
    for (name, value) in headers {
        let header_name =
            HeaderName::from_str(name).map_err(|_| AxiosError::InvalidHeader(name.clone()))?;
        let header_value =
            HeaderValue::from_str(value).map_err(|_| AxiosError::InvalidHeader(name.clone()))?;
        map.insert(header_name, header_value);
    }
    Ok(map)
}

fn from_header_map(headers: &HeaderMap) -> AxiosHeaders {
    headers
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_string(), value.to_string()))
        })
        .collect()
}
