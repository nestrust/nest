use crate::helpers::execution_context_host::{ContextArgument, ExecutionContextHost};
pub use nest_common::contracts::guard::{Guard, GuardFuture};
use std::{any::TypeId, sync::Arc};
#[derive(Default)]
pub struct GuardsConsumer;
impl GuardsConsumer {
    pub async fn tryActivate(
        &self,
        guards: &[Guard],
        args: Vec<ContextArgument>,
        instance: Option<TypeId>,
        callback: Option<String>,
        kind: Option<&str>,
    ) -> Result<bool, String> {
        if guards.is_empty() {
            return Ok(true);
        }
        let mut context = self.createContext(args, instance, callback);
        if let Some(kind) = kind {
            context.setType(kind);
        }
        for guard in guards {
            if !crate::helpers::rethrow::invoke_callback(|| guard(context.clone())).await?? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    pub fn createContext(
        &self,
        args: Vec<ContextArgument>,
        instance: Option<TypeId>,
        callback: Option<String>,
    ) -> ExecutionContextHost {
        ExecutionContextHost::new(args, instance, callback)
    }
    pub async fn pickResult(&self, result: GuardFuture) -> Result<bool, String> {
        crate::helpers::rethrow::invoke_callback(|| result).await?
    }
    /// Native equivalent of an Observable<boolean> guard. Await completion
    /// and use the last emission (an empty source is an error, not approval).
    /// Adaptation retains the existing Guard/GuardFuture ABI and short circuit.
    pub fn fromStream<S>(guard: impl Fn(ExecutionContextHost) -> S + Send + Sync + 'static) -> Guard
    where
        S: futures_util::Stream<Item = Result<bool, String>> + Send + 'static,
    {
        Self::fromAsyncStream(move |context| std::future::ready(Ok(guard(context))))
    }
    /// Native counterpart of a guard returning Promise<Observable<boolean>>.
    /// Await the source factory without starting another task, then consume its
    /// emissions in the original request context. Dropping the guard future
    /// drops the source/factory future; errors and empty streams fail closed.
    pub fn fromAsyncStream<F, S>(
        guard: impl Fn(ExecutionContextHost) -> F + Send + Sync + 'static,
    ) -> Guard
    where
        F: Future<Output = Result<S, String>> + Send + 'static,
        S: futures_util::Stream<Item = Result<bool, String>> + Send + 'static,
    {
        let guard = Arc::new(guard);
        Arc::new(move |context| {
            let guard = guard.clone();
            Box::pin(async move {
                use futures_util::StreamExt;
                let mut stream = Box::pin(guard(context).await?);
                let mut last = None;
                while let Some(value) = stream.next().await {
                    last = Some(value?);
                }
                last.ok_or_else(|| "guard stream completed without emitting a value".into())
            })
        })
    }
}
