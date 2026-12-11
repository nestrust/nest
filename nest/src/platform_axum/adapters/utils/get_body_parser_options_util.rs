//! Port path for upstream `packages/platform-express/adapters/utils/get-body-parser-options.util.ts`.

use crate::platform_axum::interfaces::{BodyParserVerify, NestAxumBodyParserOptions};

pub fn get_body_parser_options(
    raw_body: bool,
    options: Option<NestAxumBodyParserOptions>,
) -> NestAxumBodyParserOptions {
    let mut parser_options = options.unwrap_or_default();

    if raw_body {
        parser_options.verify = Some(BodyParserVerify::RawBodyParser);
    }

    parser_options
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawBodyRequest {
    pub raw_body: Option<Vec<u8>>,
}

pub fn raw_body_parser(req: &mut RawBodyRequest, buffer: Option<&[u8]>) -> bool {
    if let Some(buffer) = buffer {
        req.raw_body = Some(buffer.to_vec());
    }
    true
}
