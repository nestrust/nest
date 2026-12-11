//! Source: nestjs-upstream/packages/microservices/utils/transform-pattern.utils.ts.

pub const DEFAULT_MAX_PATTERN_DEPTH: usize =
    crate::microservices::patterns::DEFAULT_MAX_PATTERN_DEPTH;
pub const DEFAULT_MAX_PATTERN_KEYS: usize =
    crate::microservices::patterns::DEFAULT_MAX_PATTERN_KEYS;
pub type MicroservicePattern = crate::microservices::patterns::MicroservicePattern;

pub fn transform_pattern_to_route(pattern: &MicroservicePattern) -> String {
    crate::microservices::patterns::transform_pattern_to_route(pattern)
}

pub fn transform_pattern_to_route_with_limits(
    pattern: &MicroservicePattern,
    max_depth: usize,
    max_keys: usize,
) -> String {
    crate::microservices::patterns::transform_pattern_to_route_with_limits(
        pattern, max_depth, max_keys,
    )
}
