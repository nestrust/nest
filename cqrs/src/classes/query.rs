use std::marker::PhantomData;

pub type QueryResult<Q> = <Q as HasQueryResult>::Result;

pub trait HasQueryResult {
    type Result;
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Query<R> {
    result: PhantomData<fn() -> R>,
}

impl<R> Query<R> {
    pub const fn new() -> Self {
        Self {
            result: PhantomData,
        }
    }
}

impl<R> HasQueryResult for Query<R> {
    type Result = R;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_result_extracts_marker_result_type() {
        fn assert_result_type(_: QueryResult<Query<usize>>) {}

        assert_result_type(1);
    }
}
