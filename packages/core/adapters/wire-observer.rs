//! Observes the actual Hyper body/connection lifecycle without claiming socket
//! flush or peer receipt. Hook panics never corrupt the transport state.
use super::{http_hooks::*, http_server::WireBody};
use bytes::Bytes;
use http_body_util::BodyExt;
use hyper::body::{Body, Frame, SizeHint};
use std::{
    io,
    panic::{AssertUnwindSafe, catch_unwind},
    pin::Pin,
    task::{Context, Poll},
};

pub(crate) struct ConnectionObserver {
    hook: Option<ConnectionClosedHook>,
    peer: std::net::SocketAddr,
}
impl ConnectionObserver {
    pub fn new(hook: Option<ConnectionClosedHook>, peer: std::net::SocketAddr) -> Self {
        Self { hook, peer }
    }
    pub fn finish(&mut self, outcome: ConnectionOutcome) {
        if let Some(hook) = self.hook.take() {
            let event = ConnectionCompletion {
                peer: self.peer,
                outcome,
            };
            let _ = catch_unwind(AssertUnwindSafe(|| hook(event)));
        }
    }
}
impl Drop for ConnectionObserver {
    fn drop(&mut self) {
        self.finish(ConnectionOutcome::Cancelled);
    }
}
struct ObservedBody {
    inner: WireBody,
    observer: Option<(ResponseBodyFinishedHook, ResponseBodyCompletion)>,
}
impl ObservedBody {
    fn finish(&mut self, outcome: ResponseBodyOutcome) {
        if let Some((hook, mut event)) = self.observer.take() {
            event.outcome = outcome;
            let _ = catch_unwind(AssertUnwindSafe(|| hook(event)));
        }
    }
}
impl Body for ObservedBody {
    type Data = Bytes;
    type Error = io::Error;
    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        let this = self.get_mut();
        match Pin::new(&mut this.inner).poll_frame(cx) {
            Poll::Ready(Some(Ok(frame))) => {
                if let Some((_, event)) = this.observer.as_mut()
                    && let Some(bytes) = frame.data_ref()
                {
                    event.bytesProduced = event.bytesProduced.saturating_add(bytes.len() as u64);
                }
                if this.inner.is_end_stream() {
                    this.finish(ResponseBodyOutcome::Consumed);
                }
                Poll::Ready(Some(Ok(frame)))
            }
            Poll::Ready(Some(Err(error))) => {
                this.finish(ResponseBodyOutcome::Failed);
                Poll::Ready(Some(Err(error)))
            }
            Poll::Ready(None) => {
                this.finish(ResponseBodyOutcome::Consumed);
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }
    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }
    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}
impl Drop for ObservedBody {
    fn drop(&mut self) {
        self.finish(ResponseBodyOutcome::Dropped);
    }
}
pub(crate) fn observe(
    body: WireBody,
    hook: Option<ResponseBodyFinishedHook>,
    method: String,
    path: String,
    status: u16,
) -> WireBody {
    let Some(hook) = hook else {
        return body;
    };
    let mut body = ObservedBody {
        inner: body,
        observer: Some((
            hook,
            ResponseBodyCompletion {
                method,
                path,
                status,
                bytesProduced: 0,
                outcome: ResponseBodyOutcome::Dropped,
            },
        )),
    };
    if body.inner.is_end_stream() {
        body.finish(ResponseBodyOutcome::Consumed);
    }
    body.boxed_unsync()
}
