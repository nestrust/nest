use crate::{
    BodyAbortSignal, BodySource, HttpValue, StreamingBody,
    contracts::streaming_body::{ChunkFuture, StreamingBodyIterator, openStreamingBody},
};
use std::{future::Future, pin::Pin, sync::Arc};

pub type MapChunkFuture = Pin<Box<dyn Future<Output = Result<HttpValue, String>> + Send>>;
pub type ChunkMapper = Arc<dyn Fn(HttpValue) -> MapChunkFuture + Send + Sync>;

pub fn mapStreamingBody(
    body: &StreamingBody,
    project: ChunkMapper,
) -> Result<StreamingBody, String> {
    let mapped = StreamingBody::new(MappedBody {
        source: openStreamingBody(body)?,
        project,
    })
    .withHeaders(body.headers().clone());
    Ok(match body.errorHandler() {
        Some(handler) => mapped.withErrorHandler(handler.clone()),
        None => mapped,
    })
}
struct MappedBody {
    source: StreamingBodyIterator,
    project: ChunkMapper,
}
impl BodySource for MappedBody {
    fn next(&mut self) -> ChunkFuture<'_> {
        Box::pin(async move {
            match self.source.next().await? {
                Some(value) => (self.project)(value).await.map(Some),
                None => Ok(None),
            }
        })
    }
    fn cancel(&mut self) {
        self.source.cancel();
    }
    fn abortSignal(&self) -> Option<BodyAbortSignal> {
        self.source.abortSignal()
    }
}
