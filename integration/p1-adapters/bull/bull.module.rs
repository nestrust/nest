use bull::{BullmqResult, Job, Queue, QueueBuilder, RedisConnection, WorkerBuilder, WorkerHandle};
use nest_core::{
    hooks::NativeLifecycle,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, NativeProvider},
};
use serde::{Serialize, de::DeserializeOwned};
use std::{future::Future, sync::Arc};
use tokio::sync::Mutex;

#[derive(Default)]
pub struct BullModule;

pub fn get_queue_token(name: &str) -> InjectionToken {
    InjectionToken::named(bull::getQueueToken(Some(name)))
}

impl BullModule {
    pub fn register_worker<T, F, Fut>(
        name: &str,
        builder: impl Fn() -> WorkerBuilder + Send + Sync + 'static,
        process: F,
    ) -> ModuleDefinition
    where
        T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
        F: Fn(Job<T>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BullmqResult<()>> + Send + 'static,
    {
        let token = InjectionToken::named(format!("BullWorker:{name}"));
        let process = Arc::new(process);
        let provider = NativeProvider::value(
            token.clone(),
            name,
            Arc::new(Mutex::new(None::<WorkerHandle>)),
        )
        .with_lifecycle(NativeLifecycle {
            onApplicationBootstrap: Some(Arc::new(move |value, _| {
                let (builder, process) = (builder(), process.clone());
                Box::pin(async move {
                    let state = value
                        .downcast::<Mutex<Option<WorkerHandle>>>()
                        .map_err(|_| "invalid Bull worker provider")?;
                    let mut state = state.lock().await;
                    if state.is_none() {
                        let worker = builder
                            .build::<T>()
                            .await
                            .map_err(|error| error.to_string())?;
                        *state = Some(
                            worker
                                .start(move |job| process(job))
                                .await
                                .map_err(|error| error.to_string())?,
                        );
                    }
                    Ok(())
                })
            })),
            onModuleDestroy: Some(Arc::new(|value, _| {
                Box::pin(async move {
                    let state = value
                        .downcast::<Mutex<Option<WorkerHandle>>>()
                        .map_err(|_| "invalid Bull worker provider")?;
                    let handle = state.lock().await.take();
                    if let Some(handle) = handle {
                        handle.shutdown();
                        handle.wait().await.map_err(|error| error.to_string())?;
                    }
                    Ok(())
                })
            })),
            ..Default::default()
        });
        crate::module::<Self>("BullWorkerModule", vec![(token, provider)])
    }

    pub async fn register_queue<T: Serialize + DeserializeOwned + Send + Sync + 'static>(
        name: &str,
        redis_url: &str,
    ) -> BullmqResult<ModuleDefinition> {
        let queue = QueueBuilder::new(name)
            .connection(RedisConnection::new(redis_url))
            .build::<T>()
            .await?;
        Ok(Self::from_queue(name, queue))
    }

    pub fn from_queue<T: Serialize + DeserializeOwned + Send + Sync + 'static>(
        name: &str,
        queue: Queue<T>,
    ) -> ModuleDefinition {
        let token = get_queue_token(name);
        let provider = NativeProvider::value(token.clone(), name, Arc::new(queue));
        crate::module::<Self>("BullModule", vec![(token, provider)])
    }
}
