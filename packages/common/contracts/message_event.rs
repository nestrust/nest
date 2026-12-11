use super::http::HttpValue;
#[derive(Clone, Default, Debug, PartialEq)]
pub struct MessageEvent {
    pub r#type: Option<String>,
    pub id: Option<String>,
    pub retry: Option<u64>,
    pub comment: Option<String>,
    pub data: Option<HttpValue>,
}
