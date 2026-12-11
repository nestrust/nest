//! Source: nestjs-upstream/packages/core/router/sse-stream.ts.

use std::collections::BTreeMap;

use crate::core::router::RouteValue;

pub type AdditionalHeaders = BTreeMap<String, String>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WritableHeaderStream {
    pub writable_ended: bool,
    pub headers_committed: bool,
    pub status_code: Option<u16>,
    pub headers: AdditionalHeaders,
    pub chunks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageEvent {
    pub data: Option<RouteValue>,
    pub event_type: Option<String>,
    pub id: Option<String>,
    pub retry: Option<u64>,
}

impl MessageEvent {
    pub fn data(data: impl Into<RouteValue>) -> Self {
        Self {
            data: Some(data.into()),
            event_type: None,
            id: None,
            retry: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseStream {
    last_event_id: u64,
    headers_committed: bool,
    status_code: u16,
    additional_headers: AdditionalHeaders,
}

impl Default for SseStream {
    fn default() -> Self {
        Self {
            last_event_id: 0,
            headers_committed: false,
            status_code: 200,
            additional_headers: AdditionalHeaders::new(),
        }
    }
}

impl SseStream {
    /// Port of `packages/core/router/sse-stream.ts#toDataString`.
    pub fn to_data_string(data: &RouteValue) -> String {
        split_sse_data_lines(&data.as_sse_data())
            .into_iter()
            .map(|line| format!("data: {line}\n"))
            .collect::<String>()
    }

    pub fn headers_committed(&self) -> bool {
        self.headers_committed
    }

    pub fn pipe(
        &mut self,
        destination: &mut WritableHeaderStream,
        additional_headers: Option<AdditionalHeaders>,
        status_code: Option<u16>,
    ) {
        self.status_code = status_code.unwrap_or(200);
        self.additional_headers = additional_headers.unwrap_or_default();
        destination.status_code = Some(self.status_code);
    }

    pub fn commit_headers(&mut self, destination: &mut WritableHeaderStream) {
        if self.headers_committed || destination.writable_ended {
            return;
        }
        self.headers_committed = true;
        destination.headers_committed = true;
        destination.status_code = Some(self.status_code);
        destination.headers.extend(self.additional_headers.clone());
        destination
            .headers
            .insert("Content-Type".to_owned(), "text/event-stream".to_owned());
        destination
            .headers
            .insert("Connection".to_owned(), "keep-alive".to_owned());
        destination.headers.insert(
            "Cache-Control".to_owned(),
            "private, no-cache, no-store, must-revalidate, max-age=0, no-transform".to_owned(),
        );
        destination
            .headers
            .insert("Pragma".to_owned(), "no-cache".to_owned());
        destination
            .headers
            .insert("Expire".to_owned(), "0".to_owned());
        destination
            .headers
            .insert("X-Accel-Buffering".to_owned(), "no".to_owned());
        destination.chunks.push("\n".to_owned());
    }

    pub fn transform(
        &mut self,
        destination: &mut WritableHeaderStream,
        message: &MessageEvent,
    ) -> String {
        if destination.writable_ended {
            return String::new();
        }

        self.commit_headers(destination);

        let sanitize = |value: &str| value.replace(['\r', '\n'], "");
        let mut data = String::new();
        if let Some(event_type) = message
            .event_type
            .as_ref()
            .filter(|value| !value.is_empty())
        {
            data.push_str(&format!("event: {}\n", sanitize(event_type)));
        }
        if let Some(id) = &message.id {
            data.push_str(&format!("id: {}\n", sanitize(id)));
        }
        if let Some(retry) = message.retry.filter(|retry| *retry != 0) {
            data.push_str(&format!("retry: {retry}\n"));
        }
        if let Some(value) = message
            .data
            .as_ref()
            .filter(|value| value.is_sse_field_truthy())
        {
            data.push_str(&Self::to_data_string(value));
        }
        data.push('\n');
        destination.chunks.push(data.clone());
        data
    }

    pub fn write_message(
        &mut self,
        destination: &mut WritableHeaderStream,
        message: &mut MessageEvent,
    ) {
        if message.id.is_none() {
            self.last_event_id += 1;
            message.id = Some(self.last_event_id.to_string());
        }
        self.transform(destination, message);
    }
}

fn split_sse_data_lines(data: &str) -> Vec<&str> {
    if data.is_empty() {
        return vec![""];
    }

    let mut lines = Vec::new();
    let mut start = 0;
    let bytes = data.as_bytes();
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b'\r' => {
                lines.push(&data[start..index]);
                index += usize::from(index + 1 < bytes.len() && bytes[index + 1] == b'\n') + 1;
                start = index;
            }
            b'\n' => {
                lines.push(&data[start..index]);
                index += 1;
                start = index;
            }
            _ => index += 1,
        }
    }

    if start < data.len() {
        lines.push(&data[start..]);
    } else if data.ends_with(['\r', '\n']) {
        lines.push("");
    }

    lines
}
