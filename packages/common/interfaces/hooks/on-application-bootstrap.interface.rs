pub trait OnApplicationBootstrap: Send + Sync + 'static {
    fn onApplicationBootstrap(&self) -> impl Future<Output = Result<(), String>> + Send;
    fn onApplicationBootstrapCallback() -> crate::contracts::lifecycle::HookCallback
    where
        Self: Sized,
    {
        std::sync::Arc::new(|instance, _| {
            Box::pin(async move {
                let instance = instance
                    .downcast::<Self>()
                    .map_err(|_| "invalid lifecycle instance".to_owned())?;
                instance.onApplicationBootstrap().await
            })
        })
    }
}
