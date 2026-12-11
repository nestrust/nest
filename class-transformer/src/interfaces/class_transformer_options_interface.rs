use crate::interfaces::TargetMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    excludeAll,
    exposeAll,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassTransformOptions {
    pub strategy: Option<Strategy>,
    pub excludeExtraneousValues: bool,
    pub groups: Option<Vec<String>>,
    pub version: Option<f64>,
    pub excludePrefixes: Option<Vec<String>>,
    pub ignoreDecorators: bool,
    pub targetMaps: Option<Vec<TargetMap>>,
    pub enableCircularCheck: bool,
    pub enableImplicitConversion: bool,
    pub exposeDefaultValues: bool,
    pub exposeUnsetFields: bool,
}

impl Default for ClassTransformOptions {
    fn default() -> Self {
        crate::constants::defaultOptions()
    }
}
