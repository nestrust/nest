pub use crate::aggregate_root::{AggregateRoot, ApplyOptions};

pub type AbstractConstructor<T> = fn() -> T;

pub fn with_aggregate_root() -> &'static str {
    "WithAggregateRoot"
}
