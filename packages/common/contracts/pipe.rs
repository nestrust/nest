use super::instance::Instance;
use crate::enums::route_paramtypes::RouteParamtypes;
use std::{any::TypeId, future::Future, pin::Pin, sync::Arc};
pub type PipeFuture = Pin<Box<dyn Future<Output = Result<Instance, String>> + Send>>;
#[derive(Clone)]
pub struct ArgumentMetadata {
    pub metatype: Option<TypeId>,
    pub r#type: RouteParamtypes,
    pub data: Option<String>,
    pub schema: Option<Instance>,
}
#[derive(Clone)]
pub struct PipeArgumentMetadata {
    pub metatype: Option<TypeId>,
    pub r#type: &'static str,
    pub data: Option<String>,
    pub schema: Option<Instance>,
}
pub type PipeTransform = Arc<dyn Fn(Instance, PipeArgumentMetadata) -> PipeFuture + Send + Sync>;
