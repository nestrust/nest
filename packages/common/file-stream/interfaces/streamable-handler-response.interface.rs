pub use crate::contracts::streaming_body::StreamErrorHandler as StreamableFileErrorHandler;
use std::sync::Arc;
pub type StreamableFileErrorLogger = Arc<dyn Fn(&str) + Send + Sync>;
pub use crate::ResponseRef as StreamableHandlerResponse;
