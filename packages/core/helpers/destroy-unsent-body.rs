use crate::{
    injector::instance_wrapper::Instance,
    router::streaming_body::{StreamingBody, WebResponse, cancelStreamingBody},
};
pub async fn destroyUnsentBody(value: &Instance) {
    if let Some(stream) = value.downcast_ref::<crate::NativeResultStream>() {
        stream.discard();
    } else if let Some(body) = value.downcast_ref::<StreamingBody>() {
        cancelStreamingBody(body).await;
    } else if let Some(response) = value.downcast_ref::<WebResponse>()
        && let Some(body) = &response.body
    {
        cancelStreamingBody(body).await;
    }
}
