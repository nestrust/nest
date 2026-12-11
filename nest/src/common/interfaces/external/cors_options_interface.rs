//! Port path for upstream `packages/common/interfaces/external/cors-options.interface`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorsOriginPattern {
    String(String),
    Regex(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticOrigin {
    Bool(bool),
    String(String),
    Regex(String),
    List(Vec<CorsOriginPattern>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorsOrigin {
    Static(StaticOrigin),
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorsOptions {
    pub origin: Option<CorsOrigin>,
    pub methods: Option<Vec<String>>,
    pub allowed_headers: Option<Vec<String>>,
    pub exposed_headers: Option<Vec<String>>,
    pub credentials: Option<bool>,
    pub max_age: Option<u64>,
    pub preflight_continue: bool,
    pub options_success_status: Option<u16>,
}

impl Default for CorsOptions {
    fn default() -> Self {
        Self {
            origin: None,
            methods: None,
            allowed_headers: None,
            exposed_headers: None,
            credentials: None,
            max_age: None,
            preflight_continue: false,
            options_success_status: None,
        }
    }
}
