use serde::{Serialize, de::DeserializeOwned};
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy)]
pub struct ClassConstructor<T> {
    pub name: &'static str,
    _marker: PhantomData<T>,
}

impl<T> ClassConstructor<T> {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            _marker: PhantomData,
        }
    }
}

pub fn classConstructor<T>() -> ClassConstructor<T>
where
    T: Serialize + DeserializeOwned + Default + 'static,
{
    ClassConstructor::new(std::any::type_name::<T>())
}
