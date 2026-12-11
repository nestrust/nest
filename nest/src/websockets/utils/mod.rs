//! Port path for upstream `packages/websockets/utils`.

pub mod compare_element_util;
pub mod param_utils;

pub use compare_element_util::compare_element_at;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_element_at_matches_equal_values_at_index() {
        assert!(compare_element_at(Some(&[0, 1, 0]), Some(&[2, 1, 7]), 1));
        assert!(!compare_element_at(Some(&[0, 1, 0]), Some(&[2, 0, 7]), 1));
    }

    #[test]
    fn compare_element_at_requires_both_inputs() {
        assert!(!compare_element_at::<i32>(None, Some(&[1]), 0));
        assert!(!compare_element_at::<i32>(Some(&[1]), None, 0));
    }
}
