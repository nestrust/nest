use super::instance::InjectionToken;
use std::collections::BTreeMap;
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct MetadataTarget {
    pub token: InjectionToken,
    pub method: Option<String>,
}
impl MetadataTarget {
    pub fn class<T: 'static>() -> Self {
        Self {
            token: InjectionToken::of::<T>(),
            method: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum MetadataValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<MetadataValue>),
    Object(BTreeMap<String, MetadataValue>),
}

pub trait MetadataReader: Send + Sync {
    fn get(&self, key: &str, target: &MetadataTarget) -> Option<MetadataValue>;
}
#[derive(Clone)]
pub struct NativeMetadataEntry {
    pub key: String,
    pub method: Option<String>,
    pub value: MetadataValue,
}
