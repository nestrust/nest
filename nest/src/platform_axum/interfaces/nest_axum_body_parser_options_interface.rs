//! Port path for upstream `packages/platform-express/interfaces/nest-express-body-parser-options.interface.ts`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestAxumBodyParserOptions {
    pub inflate: Option<bool>,
    pub limit: Option<BodyParserLimit>,
    pub content_types: Vec<String>,
    pub verify: Option<BodyParserVerify>,
    pub extra: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyParserLimit {
    Bytes(usize),
    Text(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyParserVerify {
    RawBodyParser,
}
