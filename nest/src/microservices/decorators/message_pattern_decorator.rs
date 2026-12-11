//! Source: nestjs-upstream/packages/microservices/decorators/message-pattern.decorator.ts.

use crate::microservices::patterns::{MicroservicePattern, PatternMetadata};

pub fn message_pattern_metadata(pattern: impl Into<MicroservicePattern>) -> PatternMetadata {
    PatternMetadata::message(pattern)
}
