use crate::{
    contracts::instance::Instance, contracts::parameter_decorator::CustomParamFactory,
    contracts::pipe::PipeTransform, enums::route_paramtypes::RouteParamtypes,
};
use std::{any::TypeId, collections::BTreeMap};
#[derive(Clone)]
pub struct ParamMetadata {
    pub index: usize,
    pub kind: RouteParamtypes,
    pub data: Option<String>,
    pub metatype: Option<TypeId>,
    pub pipes: Vec<PipeTransform>,
    pub schema: Option<Instance>,
    pub factory: Option<CustomParamFactory>,
}
pub type ParamsMetadata = BTreeMap<usize, ParamMetadata>;
