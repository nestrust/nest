use crate::{
    contracts::http::{Headers, HttpValue, ResponseRef},
    contracts::instance::Instance,
    interfaces::http::HttpServer,
};
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
};
/// A latched fatal producer error, observable independently of body polling.
/// External transports may subscribe and abort the affected stream/connection.
pub type BodyAbortSignal = tokio::sync::watch::Receiver<bool>;
pub type ChunkFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Option<HttpValue>, String>> + Send + 'a>>;
pub type StreamErrorHandler =
    Arc<dyn Fn(&str, &ResponseRef, &dyn HttpServer) -> Result<(), String> + Send + Sync>;
/// Pull-based native source. A transport only requests the next chunk once
/// the preceding one has been accepted. `cancel` must be non-blocking.
pub trait BodySource: Send {
    fn next(&mut self) -> ChunkFuture<'_>;
    fn cancel(&mut self);
    /// Optional SSE producer backlog configuration. Pull-only body sources
    /// have no queued events and therefore need no backlog policy.
    fn setSsePendingDataLength(&mut self, _limit: usize) {}
    fn abortSignal(&self) -> Option<BodyAbortSignal> {
        None
    }
}
pub struct StreamingBody {
    source: Mutex<Option<Box<dyn BodySource>>>,
    headers: Headers,
    errorHandler: Option<StreamErrorHandler>,
}
impl StreamingBody {
    pub fn new(source: impl BodySource + 'static) -> Self {
        Self {
            source: Mutex::new(Some(Box::new(source))),
            headers: Headers::new(),
            errorHandler: None,
        }
    }
    pub fn fromValues(values: Vec<HttpValue>) -> Self {
        Self::new(Values(values.into_iter()))
    }
    pub fn withHeaders(mut self, headers: Headers) -> Self {
        self.headers = headers;
        self
    }
    pub fn headers(&self) -> &Headers {
        &self.headers
    }
    pub fn withErrorHandler(mut self, errorHandler: StreamErrorHandler) -> Self {
        self.errorHandler = Some(errorHandler);
        self
    }
    pub fn errorHandler(&self) -> Option<&StreamErrorHandler> {
        self.errorHandler.as_ref()
    }
}
struct Values(std::vec::IntoIter<HttpValue>);
impl BodySource for Values {
    fn next(&mut self) -> ChunkFuture<'_> {
        Box::pin(async { Ok(self.0.next()) })
    }
    fn cancel(&mut self) {
        self.0 = vec![].into_iter()
    }
}
pub struct WebResponse {
    pub status: u16,
    pub headers: Headers,
    pub body: Option<StreamingBody>,
    pub fetched: bool,
}
pub struct StreamingBodyIterator {
    source: Option<Box<dyn BodySource>>,
}
impl StreamingBodyIterator {
    pub fn abortSignal(&self) -> Option<BodyAbortSignal> {
        self.source.as_ref().and_then(|source| source.abortSignal())
    }
    pub fn setSsePendingDataLength(&mut self, limit: usize) {
        if let Some(source) = &mut self.source {
            source.setSsePendingDataLength(limit);
        }
    }
    pub async fn next(&mut self) -> Result<Option<HttpValue>, String> {
        let Some(source) = self.source.as_mut() else {
            return Ok(None);
        };
        let result = super::rethrow::invoke_callback(move || source.next())
            .await
            .and_then(|result| result);
        match result {
            Ok(Some(value)) => Ok(Some(value)),
            Ok(None) => {
                self.source.take();
                Ok(None)
            }
            Err(error) => {
                self.cancel();
                Err(error)
            }
        }
    }
    pub fn cancel(&mut self) {
        if let Some(mut source) = self.source.take() {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| source.cancel()));
        }
    }
}
impl Drop for StreamingBodyIterator {
    fn drop(&mut self) {
        self.cancel()
    }
}
impl Drop for StreamingBody {
    fn drop(&mut self) {
        if let Ok(source) = self.source.get_mut()
            && let Some(mut source) = source.take()
        {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| source.cancel()));
        }
    }
}
pub fn isWebResponse(value: &Instance) -> bool {
    value.is::<WebResponse>()
}
pub fn isStreamingBody(value: &Instance) -> bool {
    value.is::<StreamingBody>() || isWebResponse(value)
}
pub fn isStreamingBodyConsumed(body: &StreamingBody) -> bool {
    body.source.lock().unwrap().is_none()
}
pub fn openStreamingBody(body: &StreamingBody) -> Result<StreamingBodyIterator, String> {
    body.source
        .lock()
        .unwrap()
        .take()
        .map(|source| StreamingBodyIterator {
            source: Some(source),
        })
        .ok_or_else(|| "body has already been consumed".into())
}
pub async fn cancelStreamingBody(body: &StreamingBody) {
    if let Ok(mut iterator) = openStreamingBody(body) {
        iterator.cancel()
    }
}
pub fn json(value: &HttpValue) -> Result<String, String> {
    fn quote(s: &str) -> String {
        let mut out = String::from("\"");
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
    match value {
        HttpValue::Null => Ok("null".into()),
        HttpValue::Bool(v) => Ok(v.to_string()),
        HttpValue::Number(v) => Ok(if v.is_finite() {
            v.to_string()
        } else {
            "null".into()
        }),
        HttpValue::Integer(v) => Ok(v.to_string()),
        HttpValue::Unsigned(v) => Ok(v.to_string()),
        HttpValue::String(v) => Ok(quote(v)),
        HttpValue::Bytes(v) => Ok(format!(
            "[{}]",
            v.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
        )),
        HttpValue::Array(v) => Ok(format!(
            "[{}]",
            v.iter().map(json).collect::<Result<Vec<_>, _>>()?.join(",")
        )),
        HttpValue::Object(v) => Ok(format!(
            "{{{}}}",
            v.iter()
                .map(|(k, v)| Ok(format!("{}:{}", quote(k), json(v)?)))
                .collect::<Result<Vec<_>, String>>()?
                .join(",")
        )),
    }
}
pub fn toResponseChunk(value: HttpValue) -> Result<Vec<u8>, String> {
    match value {
        HttpValue::String(s) => Ok(s.into_bytes()),
        HttpValue::Bytes(b) => Ok(b),
        v => Ok(format!("{}\n", json(&v)?).into_bytes()),
    }
}
pub fn inferContentType(value: &HttpValue) -> &'static str {
    match value {
        HttpValue::String(_) => "text/plain; charset=utf-8",
        HttpValue::Bytes(_) => "application/octet-stream",
        _ => "application/x-ndjson",
    }
}
pub fn getWebResponseHeaders(response: &WebResponse) -> Headers {
    let decoded = response.fetched
        && response
            .headers
            .keys()
            .any(|k| k.eq_ignore_ascii_case("content-encoding"));
    let mut nominated = std::collections::HashSet::new();
    if response.fetched {
        for (_, values) in response
            .headers
            .iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case("connection"))
        {
            for value in values {
                nominated.extend(
                    value
                        .split(',')
                        .map(|name| name.trim().to_ascii_lowercase()),
                );
            }
        }
    }
    let mut headers = Headers::new();
    for (key, values) in &response.headers {
        let name = key.to_ascii_lowercase();
        if name == "set-cookie"
            || (response.fetched
                && (nominated.contains(&name)
                    || matches!(
                        name.as_str(),
                        "connection"
                            | "keep-alive"
                            | "proxy-connection"
                            | "te"
                            | "trailer"
                            | "transfer-encoding"
                            | "upgrade"
                    )))
            || (decoded && matches!(name.as_str(), "content-encoding" | "content-length"))
        {
            continue;
        }
        headers
            .entry(name)
            .or_default()
            .extend(values.iter().cloned());
    }
    headers
}
pub struct Readable {
    first: Option<Vec<u8>>,
    iterator: StreamingBodyIterator,
    length: Option<u64>,
    max_chunk_bytes: Option<usize>,
}
impl Readable {
    /// Platforms should observe this concurrently with socket writes, rather
    /// than waiting until the next body chunk is requested.
    pub fn abortSignal(&self) -> Option<BodyAbortSignal> {
        self.iterator.abortSignal()
    }
    /// Exact wire length, when a source can guarantee it. Transport checks it.
    pub fn withLength(mut self, length: u64) -> Self {
        self.length = Some(length);
        self
    }
    pub fn length(&self) -> Option<u64> {
        self.length
    }
    pub async fn next(&mut self) -> Result<Option<Vec<u8>>, String> {
        let chunk = if let Some(first) = self.first.take() {
            Some(first)
        } else {
            self.iterator
                .next()
                .await?
                .map(toResponseChunk)
                .transpose()?
        };
        if chunk
            .as_ref()
            .is_some_and(|v| self.max_chunk_bytes.is_some_and(|n| v.len() > n))
        {
            self.iterator.cancel();
            return Err("encoded event exceeds configured SSE byte limit".into());
        }
        Ok(chunk)
    }
    /// Zero disables this per-chunk limit; the producer queue remains independently bounded.
    pub fn withMaxChunkBytes(mut self, limit: usize) -> Self {
        self.max_chunk_bytes = (limit != 0).then_some(limit);
        self
    }
}
pub fn toReadable(iterator: StreamingBodyIterator, firstChunk: Vec<u8>) -> Readable {
    Readable {
        first: Some(firstChunk),
        iterator,
        length: None,
        max_chunk_bytes: None,
    }
}
