//! Source: nestjs-upstream/packages/common/utils/select-exception-filter-metadata.util.ts.

use std::any::{Any, TypeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionFilterMetadata {
    pub filter_name: String,
    exception_metatypes: Vec<TypeId>,
}

impl ExceptionFilterMetadata {
    pub fn catch_all(filter_name: impl Into<String>) -> Self {
        Self {
            filter_name: filter_name.into(),
            exception_metatypes: Vec::new(),
        }
    }

    pub fn for_exception<E: Any>(filter_name: impl Into<String>) -> Self {
        Self {
            filter_name: filter_name.into(),
            exception_metatypes: vec![TypeId::of::<E>()],
        }
    }

    pub fn with_exception<E: Any>(mut self) -> Self {
        self.exception_metatypes.push(TypeId::of::<E>());
        self
    }

    pub fn exception_metatypes_len(&self) -> usize {
        self.exception_metatypes.len()
    }
}

pub fn select_exception_filter_metadata<'a, E: Any>(
    filters: &'a [ExceptionFilterMetadata],
    _exception: &E,
) -> Option<&'a ExceptionFilterMetadata> {
    let exception_type = TypeId::of::<E>();
    filters.iter().find(|filter| {
        filter.exception_metatypes.is_empty()
            || filter.exception_metatypes.contains(&exception_type)
    })
}
