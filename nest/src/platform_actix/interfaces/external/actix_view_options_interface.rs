//! Port path for upstream `packages/platform-fastify/interfaces/external/fastify-view-options.interface.ts`.

use serde_json::Value as JsonValue;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixViewEngine {
    pub ejs: Option<String>,
    pub eta: Option<String>,
    pub nunjucks: Option<String>,
    pub pug: Option<String>,
    pub handlebars: Option<String>,
    pub mustache: Option<String>,
    pub art_template: Option<String>,
    pub twig: Option<String>,
    pub liquid: Option<String>,
    pub dot: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActixViewOptions {
    pub engine: ActixViewEngine,
    pub templates: Vec<String>,
    pub include_view_extension: Option<bool>,
    pub options: BTreeMap<String, JsonValue>,
    pub charset: Option<String>,
    pub max_cache: Option<u64>,
    pub production: Option<bool>,
    pub default_context: BTreeMap<String, JsonValue>,
    pub layout: Option<String>,
    pub root: Option<String>,
    pub view_ext: Option<String>,
    pub property_name: Option<String>,
    pub async_property_name: Option<String>,
}
