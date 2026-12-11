use super::route_conflict_detector::{PathSegment, RouteConflictDetector, SegmentKind};
pub struct RouteSpecificitySorter;
impl RouteSpecificitySorter {
    pub fn sort<T: Clone>(routes: &[T], path: impl Fn(&T) -> &str) -> Vec<T> {
        let mut entries: Vec<_> = routes
            .iter()
            .map(|r| (r, RouteConflictDetector::tokenizePath(path(r))))
            .collect();
        entries.sort_by(|a, b| Self::comparePathSpecificity(&a.1, &b.1));
        entries.into_iter().map(|(r, _)| r.clone()).collect()
    }
    fn comparePathSpecificity(left: &[PathSegment], right: &[PathSegment]) -> std::cmp::Ordering {
        for i in 0..left.len().max(right.len()) {
            let a = left.get(i).map_or_else(
                || Self::getEndKind(left),
                |s| Self::rankSegmentByKind(s.kind),
            );
            let b = right.get(i).map_or_else(
                || Self::getEndKind(right),
                |s| Self::rankSegmentByKind(s.kind),
            );
            let order = a.cmp(&b);
            if !order.is_eq() {
                return order;
            }
        }
        std::cmp::Ordering::Equal
    }
    fn getEndKind(segments: &[PathSegment]) -> u8 {
        if segments.iter().any(|s| s.kind == SegmentKind::Wildcard) {
            5
        } else {
            1
        }
    }
    fn rankSegmentByKind(kind: SegmentKind) -> u8 {
        match kind {
            SegmentKind::Literal => 0,
            SegmentKind::Mixed => 2,
            SegmentKind::Param => 3,
            SegmentKind::Wildcard => 4,
        }
    }
}
