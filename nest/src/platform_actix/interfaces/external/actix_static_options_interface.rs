//! Port path for upstream `packages/platform-fastify/interfaces/external/fastify-static-options.interface.ts`.

use serde_json::Value as JsonValue;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixStaticSendOptions {
    pub accept_ranges: Option<bool>,
    pub cache_control: Option<bool>,
    pub dotfiles: Option<String>,
    pub etag: Option<bool>,
    pub extensions: Vec<String>,
    pub immutable: Option<bool>,
    pub index: Option<StaticIndex>,
    pub last_modified: Option<bool>,
    pub max_age: Option<StaticMaxAge>,
    pub serve_dot_files: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticIndex {
    Disabled,
    File(String),
    Files(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticMaxAge {
    Seconds(u64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListDir {
    pub href: String,
    pub name: String,
    pub extended_info: Option<ExtendedInformation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListFile {
    pub href: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtendedInformation {
    pub file_count: u64,
    pub total_file_count: u64,
    pub folder_count: u64,
    pub total_folder_count: u64,
    pub total_size: u64,
    pub last_modified: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListOptionsFormat {
    Json,
    Html,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListOptions {
    pub format: ListOptionsFormat,
    pub names: Vec<String>,
    pub extended_folder_info: Option<bool>,
    pub json_format: Option<String>,
    pub render: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixStaticOptions {
    pub root: Vec<String>,
    pub prefix: Option<String>,
    pub prefix_avoid_trailing_slash: Option<bool>,
    pub serve: Option<bool>,
    pub decorate_reply: Option<bool>,
    pub schema_hide: Option<bool>,
    pub set_headers: Option<String>,
    pub redirect: Option<bool>,
    pub wildcard: Option<bool>,
    pub list: Option<ListOptions>,
    pub allowed_path: Option<String>,
    pub pre_compressed: Option<bool>,
    pub send: ActixStaticSendOptions,
    pub constraints: Option<BTreeMap<String, JsonValue>>,
}

impl ActixStaticOptions {
    pub fn new(root: impl Into<String>) -> Self {
        Self {
            root: vec![root.into()],
            prefix: None,
            prefix_avoid_trailing_slash: None,
            serve: None,
            decorate_reply: None,
            schema_hide: None,
            set_headers: None,
            redirect: None,
            wildcard: None,
            list: None,
            allowed_path: None,
            pre_compressed: None,
            send: ActixStaticSendOptions::default(),
            constraints: None,
        }
    }
}
