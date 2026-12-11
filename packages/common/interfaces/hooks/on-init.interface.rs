pub trait OnModuleInit: Send + Sync + 'static {
    fn onModuleInit(&self) -> impl Future<Output = Result<(), String>> + Send;
    fn onModuleInitCallback() -> crate::contracts::lifecycle::HookCallback
    where
        Self: Sized,
    {
        std::sync::Arc::new(|instance, _| {
            Box::pin(async move {
                let instance = instance
                    .downcast::<Self>()
                    .map_err(|_| "invalid lifecycle instance".to_owned())?;
                instance.onModuleInit().await
            })
        })
    }
}
