//! Source: nestjs-upstream/packages/websockets/utils/compare-element.util.ts.

pub fn compare_element_at<T: PartialEq>(
    prev: Option<&[T]>,
    curr: Option<&[T]>,
    index: usize,
) -> bool {
    match (prev, curr) {
        (Some(prev), Some(curr)) => prev.get(index) == curr.get(index),
        _ => false,
    }
}
