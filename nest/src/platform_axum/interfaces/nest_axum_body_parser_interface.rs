//! Port path for upstream `packages/platform-express/interfaces/nest-express-body-parser.interface.ts`.

use super::NestAxumBodyParserOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestAxumBodyParserType {
    Json,
    Urlencoded,
    Text,
    Raw,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumBodyParserRegistration {
    pub parser: NestAxumBodyParserType,
    pub options: NestAxumBodyParserOptions,
}
