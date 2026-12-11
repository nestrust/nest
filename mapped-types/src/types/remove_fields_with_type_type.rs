//! Port of upstream `lib/types/remove-fields-with-type.type.ts`.

use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveFieldsWithType<T, Type> {
    _marker: PhantomData<(T, Type)>,
}

impl<T, Type> Default for RemoveFieldsWithType<T, Type> {
    fn default() -> Self {
        Self {
            _marker: PhantomData,
        }
    }
}
