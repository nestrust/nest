use crate::router::interfaces::exceptions_filter_interface::ExceptionFilterMetadata;
#[derive(Default)]
pub struct BaseExceptionFilterContext;
impl BaseExceptionFilterContext {
    pub fn createConcreteContext(
        &self,
        metadata: &[ExceptionFilterMetadata],
    ) -> Vec<ExceptionFilterMetadata> {
        metadata.to_vec()
    }
}
