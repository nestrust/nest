use std::marker::PhantomData;

/// Traceable Rust placeholder for the TypeScript `Type<T>` constructor shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type<T = ()> {
    pub name: String,
    marker: PhantomData<T>,
}

impl<T> Type<T> {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            marker: PhantomData,
        }
    }
}

/// Type-level helper from upstream. In Rust callback stripping is represented
/// by constructing strategy wrappers with callback-free argument vectors.
pub type WithoutCallback<T> = T;
