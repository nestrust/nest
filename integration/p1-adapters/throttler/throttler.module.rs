use nest_common::{
    HttpError, IntoNativeResponse, RouteFailure, contracts::interceptor::NestInterceptor,
};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use throttler::{ThrottlerStorage, ThrottlerStorageService};

#[derive(Clone, Copy)]
pub struct ThrottlerPolicy {
    pub limit: u64,
    pub ttl: Duration,
    pub block_for: Duration,
}

#[derive(Default)]
pub struct ThrottlerModule;

impl ThrottlerModule {
    pub fn for_root(storage: ThrottlerStorageService) -> ModuleDefinition {
        let token = InjectionToken::of::<Mutex<ThrottlerStorageService>>();
        let provider = NativeProvider::value(
            token.clone(),
            "ThrottlerStorage",
            Arc::new(Mutex::new(storage)),
        );
        crate::module::<Self>("ThrottlerModule", vec![(token, provider)])
    }
}

pub struct ThrottlerGuard;

impl ThrottlerGuard {
    pub fn enforce(
        storage: Arc<Mutex<ThrottlerStorageService>>,
        policy: ThrottlerPolicy,
    ) -> NestInterceptor {
        Arc::new(move |context, next| {
            let storage = storage.clone();
            Box::pin(async move {
                let http = context.switchToHttp();
                let Some(request) = http.request() else {
                    return next().await;
                };
                let key = format!(
                    "{}|{}|{}",
                    request.ip.as_deref().unwrap_or("unknown"),
                    context.getHandler().unwrap_or(&request.path),
                    request.method
                );
                let result = storage
                    .lock()
                    .unwrap_or_else(|err| err.into_inner())
                    .increment(
                        &key,
                        u64::try_from(policy.ttl.as_millis()).unwrap_or(u64::MAX),
                        policy.limit,
                        u64::try_from(policy.block_for.as_millis()).unwrap_or(u64::MAX),
                        "http",
                    );
                if result.isBlocked {
                    return RouteFailure(HttpError::new(429, "Too Many Requests"))
                        .into_native_response();
                }
                next().await
            })
        })
    }
}
