//! Source: nestjs-upstream/packages/core/router/interfaces/route-path-metadata.interface.ts.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoutePathMetadata<'a> {
    pub global_prefix: Option<&'a str>,
    pub module_path: Option<&'a str>,
    pub controller_path: Option<&'a str>,
    pub method_path: Option<&'a str>,
    pub controller_version: Option<&'a str>,
    pub method_version: Option<&'a str>,
}
