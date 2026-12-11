use super::params_token_factory::ParamsTokenFactory;
use crate::injector::instance_wrapper::Instance;
pub use nest_common::contracts::pipe::*;

pub(crate) enum PipeInvocationError {
    Legacy(String),
    Typed(crate::HttpError),
}
impl From<String> for PipeInvocationError {
    fn from(error: String) -> Self {
        Self::Legacy(error)
    }
}

#[derive(Default)]
pub struct PipesConsumer {
    paramsTokenFactory: ParamsTokenFactory,
}
impl PipesConsumer {
    pub async fn apply(
        &self,
        value: Instance,
        metadata: ArgumentMetadata,
        pipes: &[PipeTransform],
    ) -> Result<Instance, String> {
        let token = self
            .paramsTokenFactory
            .exchangeEnumForString(metadata.r#type);
        self.applyPipes(
            value,
            PipeArgumentMetadata {
                metatype: metadata.metatype,
                r#type: token,
                data: metadata.data,
                schema: metadata.schema,
            },
            pipes,
        )
        .await
    }
    pub async fn applyPipes(
        &self,
        mut value: Instance,
        metadata: PipeArgumentMetadata,
        transforms: &[PipeTransform],
    ) -> Result<Instance, String> {
        for pipe in transforms {
            value = crate::helpers::rethrow::invoke_callback(|| pipe(value, metadata.clone()))
                .await??;
            if value.is::<crate::RouteFailure>() {
                break;
            }
        }
        Ok(value)
    }
    // Explicit Rust future input replaces JavaScript duck-typed thenables.
    pub async fn applyDeferred(
        &self,
        value: PipeFuture,
        metadata: ArgumentMetadata,
        pipes: &[PipeTransform],
    ) -> Result<Instance, String> {
        self.apply(
            crate::helpers::rethrow::invoke_callback(|| value).await??,
            metadata,
            pipes,
        )
        .await
    }
}
