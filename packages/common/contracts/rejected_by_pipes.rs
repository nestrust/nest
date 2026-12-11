use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
/// Native request extension. Each request owns its marker.
#[derive(Clone, Default, Debug)]
pub struct RejectedByPipes(Arc<AtomicBool>);
pub fn markRejectedByPipes(request: Option<&RejectedByPipes>) {
    if let Some(request) = request {
        request.0.store(true, Ordering::Release);
    }
}
pub fn isRejectedByPipes(request: Option<&RejectedByPipes>) -> bool {
    request.is_some_and(|request| request.0.load(Ordering::Acquire))
}
