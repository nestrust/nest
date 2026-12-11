use serde_json::Value;

pub type Method = String;

#[derive(Clone, Debug, Default)]
pub struct AxiosRequestConfig {
    pub method: Option<Method>,
    pub timeout: Option<u64>,
    pub headers: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AxiosResponse<T = Value> {
    pub data: T,
    pub status: u16,
    pub statusText: String,
}
