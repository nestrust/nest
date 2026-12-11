use super::native_pipe::{NativePipe, TransformFuture, native_pipe};
use crate::{HttpValue, Instance, contracts::pipe::PipeArgumentMetadata};
use std::sync::Arc;

#[derive(Clone)]
pub struct DefaultValuePipe {
    defaultValue: Instance,
}
impl Default for DefaultValuePipe {
    fn default() -> Self {
        Self::new(HttpValue::Null)
    }
}
impl DefaultValuePipe {
    pub fn new<T: Send + Sync + 'static>(defaultValue: T) -> Self {
        Self {
            defaultValue: Arc::new(defaultValue),
        }
    }
    pub fn transform(&self, value: Instance) -> Instance {
        let missing = value.is::<()>()
            || value
                .downcast_ref::<f64>()
                .is_some_and(|number| number.is_nan())
            || value.downcast_ref::<HttpValue>().is_some_and(|input| {
                matches!(input, HttpValue::Null)
                    || matches!(input, HttpValue::Number(number) if number.is_nan())
            });
        if missing {
            self.defaultValue.clone()
        } else {
            value
        }
    }
}
impl NativePipe for DefaultValuePipe {
    fn run(self: Arc<Self>, value: Instance, _: PipeArgumentMetadata) -> TransformFuture {
        Box::pin(async move { Ok(self.transform(value)) })
    }
}
native_pipe!(DefaultValuePipe);
