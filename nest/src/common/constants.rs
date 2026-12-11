//! Metadata keys from upstream `packages/common/constants.ts`.

pub const MODULE_METADATA_IMPORTS: &str = "imports";
pub const MODULE_METADATA_PROVIDERS: &str = "providers";
pub const MODULE_METADATA_CONTROLLERS: &str = "controllers";
pub const MODULE_METADATA_EXPORTS: &str = "exports";

pub const GLOBAL_MODULE_METADATA: &str = "__module:global__";
pub const HOST_METADATA: &str = "host";
pub const PATH_METADATA: &str = "path";
pub const PARAMTYPES_METADATA: &str = "design:paramtypes";
pub const SELF_DECLARED_DEPS_METADATA: &str = "self:paramtypes";
pub const OPTIONAL_DEPS_METADATA: &str = "optional:paramtypes";
pub const PROPERTY_DEPS_METADATA: &str = "self:properties_metadata";
pub const OPTIONAL_PROPERTY_DEPS_METADATA: &str = "optional:properties_metadata";
pub const SCOPE_OPTIONS_METADATA: &str = "scope:options";
pub const METHOD_METADATA: &str = "method";
pub const ROUTE_ARGS_METADATA: &str = "__routeArguments__";
pub const CUSTOM_ROUTE_ARGS_METADATA: &str = "__customRouteArgs__";
pub const FILTER_CATCH_EXCEPTIONS: &str = "__filterCatchExceptions__";

pub const PIPES_METADATA: &str = "__pipes__";
pub const GUARDS_METADATA: &str = "__guards__";
pub const INTERCEPTORS_METADATA: &str = "__interceptors__";
pub const EXCEPTION_FILTERS_METADATA: &str = "__exceptionFilters__";

pub const RENDER_METADATA: &str = "__renderTemplate__";
pub const HTTP_CODE_METADATA: &str = "__httpCode__";
pub const MODULE_PATH: &str = "__module_path__";
pub const HEADERS_METADATA: &str = "__headers__";
pub const REDIRECT_METADATA: &str = "__redirect__";
pub const RESPONSE_PASSTHROUGH_METADATA: &str = "__responsePassthrough__";
pub const SSE_METADATA: &str = "__sse__";
pub const VERSION_METADATA: &str = "__version__";
pub const INJECTABLE_WATERMARK: &str = "__injectable__";
pub const CONTROLLER_WATERMARK: &str = "__controller__";
pub const CATCH_WATERMARK: &str = "__catch__";
pub const ENTRY_PROVIDER_WATERMARK: &str = "__entryProvider__";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnhancerSubtype {
    Guard,
    Interceptor,
    Pipe,
    Filter,
}

pub const ENHANCER_KEY_TO_SUBTYPE_MAP: [(&str, EnhancerSubtype); 4] = [
    (GUARDS_METADATA, EnhancerSubtype::Guard),
    (INTERCEPTORS_METADATA, EnhancerSubtype::Interceptor),
    (PIPES_METADATA, EnhancerSubtype::Pipe),
    (EXCEPTION_FILTERS_METADATA, EnhancerSubtype::Filter),
];

pub fn enhancer_subtype_for_key(key: &str) -> Option<EnhancerSubtype> {
    ENHANCER_KEY_TO_SUBTYPE_MAP
        .iter()
        .find_map(|(metadata_key, subtype)| (*metadata_key == key).then_some(*subtype))
}

#[cfg(test)]
mod tests {
    use super::{
        EXCEPTION_FILTERS_METADATA, EnhancerSubtype, GUARDS_METADATA, INTERCEPTORS_METADATA,
        PIPES_METADATA, enhancer_subtype_for_key,
    };

    #[test]
    fn enhancer_metadata_keys_map_to_upstream_subtypes() {
        assert_eq!(
            enhancer_subtype_for_key(GUARDS_METADATA),
            Some(EnhancerSubtype::Guard)
        );
        assert_eq!(
            enhancer_subtype_for_key(INTERCEPTORS_METADATA),
            Some(EnhancerSubtype::Interceptor)
        );
        assert_eq!(
            enhancer_subtype_for_key(PIPES_METADATA),
            Some(EnhancerSubtype::Pipe)
        );
        assert_eq!(
            enhancer_subtype_for_key(EXCEPTION_FILTERS_METADATA),
            Some(EnhancerSubtype::Filter)
        );
        assert_eq!(enhancer_subtype_for_key("unknown"), None);
    }
}
