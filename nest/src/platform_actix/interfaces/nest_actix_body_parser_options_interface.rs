//! Port path for upstream `packages/platform-fastify/interfaces/nest-fastify-body-parser-options.interface.ts`.

use serde_json::Value as JsonValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActixBodyParserKind {
    Buffer,
    String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestActixBodyParserOptions {
    pub body_limit: Option<usize>,
    pub content_type: Option<String>,
    pub extra: JsonValue,
}
