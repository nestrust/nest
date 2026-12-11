use std::any::{Any, TypeId};

#[derive(Debug, Default)]
pub struct AggregateRootStorage {
    storage: Vec<TypeId>,
}

impl AggregateRootStorage {
    pub fn new() -> Self {
        Self {
            storage: Vec::new(),
        }
    }

    pub fn add<T>(&mut self)
    where
        T: Any,
    {
        self.storage.push(TypeId::of::<T>());
    }

    pub fn drain(&mut self) -> Vec<TypeId> {
        self.storage.drain(..).collect()
    }

    pub fn len(&self) -> usize {
        self.storage.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
}
