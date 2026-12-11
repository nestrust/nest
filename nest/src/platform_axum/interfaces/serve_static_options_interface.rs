//! Port path for upstream `packages/platform-express/interfaces/serve-static-options.interface.ts`.

use super::BodyParserLimit;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServeStaticOptions {
    pub dotfiles: Option<String>,
    pub etag: Option<bool>,
    pub extensions: Vec<String>,
    pub fallthrough: Option<bool>,
    pub immutable: Option<bool>,
    pub index: StaticIndexOption,
    pub last_modified: Option<bool>,
    pub max_age: Option<BodyParserLimit>,
    pub redirect: Option<bool>,
    pub set_headers: Option<String>,
    pub prefix: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum StaticIndexOption {
    #[default]
    Default,
    Disabled,
    File(String),
    Files(Vec<String>),
}
