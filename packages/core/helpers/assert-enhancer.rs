use crate::{
    errors::{exceptions::InvalidEnhancerException, messages::INVALID_FILTER_MESSAGE},
    injector::instance_wrapper::Instance,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnhancerKind {
    Guard,
    Interceptor,
    Pipe,
}
impl EnhancerKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Guard => "guard",
            Self::Interceptor => "interceptor",
            Self::Pipe => "pipe",
        }
    }
    pub fn method(self) -> &'static str {
        match self {
            Self::Guard => "canActivate",
            Self::Interceptor => "intercept",
            Self::Pipe => "transform",
        }
    }
}
pub fn describeEnhancer(value: &Instance) -> String {
    if let Some(v) = value.downcast_ref::<String>() {
        return v.clone();
    }
    if let Some(v) = value.downcast_ref::<bool>() {
        return v.to_string();
    }
    if let Some(v) = value.downcast_ref::<i64>() {
        return v.to_string();
    }
    format!("an instance of native type {:?}", value.as_ref().type_id())
}
pub fn assertEnhancer(
    enhancer: &Instance,
    kind: EnhancerKind,
    description: Option<&str>,
) -> Result<(), InvalidEnhancerException> {
    let valid = match kind {
        EnhancerKind::Guard => enhancer.is::<crate::guards::guards_consumer::Guard>(),
        EnhancerKind::Interceptor => {
            enhancer.is::<crate::interceptors::interceptors_consumer::NestInterceptor>()
        }
        EnhancerKind::Pipe => enhancer.is::<crate::pipes::pipes_consumer::PipeTransform>(),
    };
    if valid {
        Ok(())
    } else {
        Err(InvalidEnhancerException::new(
            kind.name(),
            kind.method(),
            &description
                .map(str::to_owned)
                .unwrap_or_else(|| describeEnhancer(enhancer)),
        ))
    }
}
/// Invalid filters warn and are skipped. Guards/pipes/interceptors fail closed.
pub fn warnOnInvalidFilter(
    filter: &Instance,
    description: Option<&str>,
    warn: impl FnOnce(&str),
) -> bool {
    let valid = filter
        .is::<crate::router::interfaces::exceptions_filter_interface::ExceptionFilterMetadata>(
    )
        || filter
            .is::<crate::router::interfaces::exceptions_filter_interface::SelectedExceptionFilter>(
            )
        || filter.is::<crate::exceptions::external_exceptions_handler::ExternalFilterMetadata>()
        || filter.is::<crate::exceptions::external_exceptions_handler::SelectedExternalFilter>();
    if !valid {
        warn(&INVALID_FILTER_MESSAGE(
            &description
                .map(str::to_owned)
                .unwrap_or_else(|| describeEnhancer(filter)),
        ));
    }
    valid
}
