//! Source: nestjs-upstream/packages/microservices/decorators/event-pattern.decorator.ts.

use crate::microservices::patterns::{MicroservicePattern, PatternMetadata};

pub fn event_pattern_metadata(pattern: impl Into<MicroservicePattern>) -> PatternMetadata {
    PatternMetadata::event(pattern)
}
