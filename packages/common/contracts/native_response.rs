use super::{
    http::HttpValue,
    http_error::HttpError,
    instance::Instance,
    interceptor::NativeResultStream,
    message_event::MessageEvent,
    streaming_body::{StreamingBody, WebResponse},
};
use std::sync::Arc;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedirectResponse {
    pub url: String,
    pub statusCode: Option<u16>,
}
#[derive(Clone, Debug)]
pub struct RouteFailure(pub HttpError);
impl IntoNativeResponse for RouteFailure {
    fn into_native_response(self) -> Result<Instance, String> {
        Ok(Arc::new(self))
    }
}
impl<T: IntoNativeResponse> IntoNativeResponse for Result<T, HttpError> {
    fn into_native_response(self) -> Result<Instance, String> {
        match self {
            Ok(v) => v.into_native_response(),
            Err(e) => RouteFailure(e).into_native_response(),
        }
    }
}
pub trait IntoNativeResponse {
    fn into_native_response(self) -> Result<Instance, String>;
}
impl IntoNativeResponse for NativeResultStream {
    fn into_native_response(self) -> Result<Instance, String> {
        Ok(Arc::new(self))
    }
}
impl IntoNativeResponse for MessageEvent {
    fn into_native_response(self) -> Result<Instance, String> {
        Ok(Arc::new(self))
    }
}
impl IntoNativeResponse for StreamingBody {
    fn into_native_response(self) -> Result<Instance, String> {
        Ok(Arc::new(self))
    }
}
impl IntoNativeResponse for WebResponse {
    fn into_native_response(self) -> Result<Instance, String> {
        Ok(Arc::new(self))
    }
}
impl IntoNativeResponse for Instance {
    fn into_native_response(self) -> Result<Instance, String> {
        Ok(self)
    }
}
impl IntoNativeResponse for HttpValue {
    fn into_native_response(self) -> Result<Instance, String> {
        Ok(Arc::new(self))
    }
}
impl IntoNativeResponse for String {
    fn into_native_response(self) -> Result<Instance, String> {
        HttpValue::String(self).into_native_response()
    }
}
impl IntoNativeResponse for &str {
    fn into_native_response(self) -> Result<Instance, String> {
        self.to_owned().into_native_response()
    }
}
impl IntoNativeResponse for bool {
    fn into_native_response(self) -> Result<Instance, String> {
        HttpValue::Bool(self).into_native_response()
    }
}
impl IntoNativeResponse for () {
    fn into_native_response(self) -> Result<Instance, String> {
        HttpValue::Null.into_native_response()
    }
}
impl IntoNativeResponse for Vec<u8> {
    fn into_native_response(self) -> Result<Instance, String> {
        HttpValue::Bytes(self).into_native_response()
    }
}
impl<T: IntoNativeResponse> IntoNativeResponse for Option<T> {
    fn into_native_response(self) -> Result<Instance, String> {
        match self {
            Some(value) => value.into_native_response(),
            None => ().into_native_response(),
        }
    }
}
impl<T: IntoNativeResponse> IntoNativeResponse for Result<T, String> {
    fn into_native_response(self) -> Result<Instance, String> {
        self?.into_native_response()
    }
}
/// Extract a typed handler argument with an explicit diagnostic on mismatch.
/// Arc<T> parameters preserve identity; owned T requires Clone. String conversion
/// is supported from HttpValue::String but not arbitrary JSON coercion.
pub fn nativeRouteArgument<T: Send + Sync + 'static>(
    value: Instance,
    index: usize,
) -> Result<Arc<T>, String> {
    if let Ok(typed) = value.clone().downcast::<T>() {
        return Ok(typed);
    }
    if let Some(n) = value
        .downcast_ref::<HttpValue>()
        .and_then(HttpValue::exact_integer)
    {
        macro_rules! checked_integer {
            ($($t:ty),*) => {$(
                if std::any::TypeId::of::<T>() == std::any::TypeId::of::<$t>() {
                    let n = <$t>::try_from(n).map_err(|_| format!("route argument {index}: integer out of range"))?;
                    let converted: Instance = Arc::new(n);
                    return converted.downcast::<T>().map_err(|_| format!("route argument {index}: integer type mismatch"));
                }
            )*};
        }
        checked_integer!(
            i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
        );
    }
    let converted: Option<Instance> = match value.downcast_ref::<HttpValue>() {
        Some(HttpValue::String(text)) => Some(Arc::new(text.clone())),
        Some(HttpValue::Bytes(bytes)) => Some(Arc::new(bytes.clone())),
        Some(HttpValue::Bool(flag)) => Some(Arc::new(*flag)),
        Some(HttpValue::Number(n))
            if std::any::TypeId::of::<T>() == std::any::TypeId::of::<f32>()
                && n.is_finite()
                && n.abs() <= f32::MAX as f64 =>
        {
            Some(Arc::new(*n as f32))
        }
        Some(HttpValue::Number(n)) => Some(Arc::new(*n)),
        Some(HttpValue::Array(values)) => Some(Arc::new(values.clone())),
        Some(HttpValue::Object(values)) => Some(Arc::new(values.clone())),
        _ => None,
    };
    if let Some(converted) = converted
        && let Ok(typed) = converted.downcast::<T>()
    {
        return Ok(typed);
    }
    Err(format!(
        "route argument {index}: expected {}",
        std::any::type_name::<T>()
    ))
}

/// Convert input exactly once before invoking the handler. Keep the typed Arc
/// so the generated argument extractor only performs a downcast afterwards.
pub fn validateNativeRouteArgument<T: Send + Sync + 'static>(
    value: Instance,
) -> Result<Instance, String> {
    nativeRouteArgument::<T>(value, 0).map(|typed| typed as Instance)
}
pub fn validateOptionalNativeRouteArgument<T: Send + Sync + 'static>(
    value: Instance,
) -> Result<Instance, String> {
    if matches!(value.downcast_ref::<HttpValue>(), Some(HttpValue::Null)) {
        Ok(value)
    } else {
        validateNativeRouteArgument::<T>(value)
    }
}

pub fn nativeOptionalRouteArgument<T: Send + Sync + 'static>(
    value: Instance,
    index: usize,
) -> Result<Option<Arc<T>>, String> {
    if matches!(value.downcast_ref::<HttpValue>(), Some(HttpValue::Null)) {
        return Ok(None);
    }
    nativeRouteArgument(value, index).map(Some)
}
macro_rules! native_response_value {
    ($type:ty, $convert:expr) => {
        impl IntoNativeResponse for $type {
            fn into_native_response(self) -> Result<Instance, String> {
                ($convert)(self).into_native_response()
            }
        }
    };
}
native_response_value!(u8, |v: u8| HttpValue::Number(f64::from(v)));
native_response_value!(u16, |v: u16| HttpValue::Number(f64::from(v)));
native_response_value!(u32, |v: u32| HttpValue::Number(f64::from(v)));
native_response_value!(i8, |v: i8| HttpValue::Number(f64::from(v)));
native_response_value!(i16, |v: i16| HttpValue::Number(f64::from(v)));
native_response_value!(i32, |v: i32| HttpValue::Number(f64::from(v)));
native_response_value!(f32, |v: f32| HttpValue::Number(f64::from(v)));
native_response_value!(f64, HttpValue::Number);
native_response_value!(i64, HttpValue::from_i64);
native_response_value!(u64, HttpValue::from_u64);
native_response_value!(isize, |v: isize| HttpValue::from_i64(v as i64));
native_response_value!(usize, |v: usize| HttpValue::from_u64(v as u64));
native_response_value!(Vec<HttpValue>, HttpValue::Array);
native_response_value!(std::collections::BTreeMap<String,HttpValue>, HttpValue::Object);
macro_rules! native_response_instance {
    ($type:ty) => {
        impl IntoNativeResponse for $type {
            fn into_native_response(self) -> Result<Instance, String> {
                Ok(Arc::new(self))
            }
        }
    };
}
native_response_instance!(RedirectResponse);
