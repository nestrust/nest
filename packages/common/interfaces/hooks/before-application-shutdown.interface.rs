pub trait BeforeApplicationShutdown: Send + Sync + 'static {
    fn beforeApplicationShutdown(
        &self,
        signal: Option<String>,
    ) -> impl Future<Output = Result<(), String>> + Send;
    fn beforeApplicationShutdownCallback() -> crate::contracts::lifecycle::HookCallback
    where
        Self: Sized,
    {
        std::sync::Arc::new(|instance, signal| {
            Box::pin(async move {
                let instance = instance
                    .downcast::<Self>()
                    .map_err(|_| "invalid lifecycle instance".to_owned())?;
                instance.beforeApplicationShutdown(signal).await
            })
        })
    }
}
