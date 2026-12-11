use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HierarchyOrder {
    ASC,
    DESC,
}
pub fn getSortedHierarchyLevels<T>(
    groups: &HashMap<usize, Vec<T>>,
    order: HierarchyOrder,
) -> Vec<usize> {
    let mut levels: Vec<_> = groups.keys().copied().collect();
    levels.sort_unstable();
    if order == HierarchyOrder::DESC {
        levels.reverse();
    }
    levels
}
