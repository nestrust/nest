use super::routes_mapper::RouteInfo;
use crate::{
    adapters::HttpRequest,
    application_config::{VersioningOptions, VersioningType},
    router::{route_conflict_detector::RoutePattern, utils::isRequestMethodAll},
};
pub fn isStaticPath(path: &str) -> bool {
    !path.contains([
        ':', '*', '?', '+', '(', ')', '[', ']', '{', '}', '!', '\\', '$',
    ])
}
pub fn stripEndSlashes(path: &str) -> &str {
    path.trim_end_matches('/')
}
/// For exclusions, ambiguous targets must run the middleware, not bypass it.
/// This is conservative for the native router and proxies with different normalization.
pub fn isSafeExclusionPath(path: &str) -> bool {
    if !path.starts_with('/') || path.contains('#') {
        return false;
    }
    let pathname = path.split('?').next().unwrap_or(path);
    if pathname.contains([';', '\\', '\n', '\r', '\u{2028}', '\u{2029}'])
        || pathname.contains("//")
        || pathname.split('/').any(|p| p == "." || p == "..")
    {
        return false;
    }
    if pathname.bytes().any(|b| b.is_ascii_control()) {
        return false;
    }
    let bytes = pathname.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            i += 1;
            continue;
        }
        let Some(hex) = bytes.get(i + 1..i + 3) else {
            return false;
        };
        let Some(high) = (hex[0] as char).to_digit(16) else {
            return false;
        };
        let Some(low) = (hex[1] as char).to_digit(16) else {
            return false;
        };
        let decoded = (high * 16 + low) as u8;
        // `%25` can be decoded twice by a proxy. Encoded delimiters and
        // controls must never turn a protected path into an excluded one.
        if decoded.is_ascii_control() || b"./\\;?%#".contains(&decoded) {
            return false;
        }
        i += 3;
    }
    let lower = pathname.to_ascii_lowercase();
    !["%e2%80%a8", "%e2%80%a9"].iter().any(|x| lower.contains(x))
}
/// Separators inside quoted strings and escaped quotes are not delimiters.
fn splitOutsideQuotes(value: &str, separator: char) -> Vec<&str> {
    let mut result = Vec::new();
    let (mut start, mut quoted, mut escaped) = (0, false, false);
    for (i, ch) in value.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            quoted = !quoted;
        } else if !quoted && ch == separator {
            result.push(&value[start..i]);
            start = i + ch.len_utf8();
        }
    }
    result.push(&value[start..]);
    result
}
pub fn getMediaTypeVersion<'a>(
    headers: impl IntoIterator<Item = &'a str>,
    key: &str,
) -> Option<String> {
    if key.is_empty() {
        return None;
    }
    for header in headers {
        for media in splitOutsideQuotes(header, ',') {
            for parameter in splitOutsideQuotes(media, ';').into_iter().skip(1) {
                if let Some(version) = parameter.trim().strip_prefix(key) {
                    if let Some(quoted) =
                        version.strip_prefix('"').and_then(|v| v.strip_suffix('"'))
                    {
                        let mut value = String::new();
                        let mut chars = quoted.chars();
                        while let Some(ch) = chars.next() {
                            value.push(if ch == '\\' {
                                chars.next().unwrap_or(ch)
                            } else {
                                ch
                            });
                        }
                        return Some(value);
                    }
                    return Some(version.to_owned());
                }
            }
        }
    }
    None
}
/// Freeze custom extraction once for the owned request entering dispatch.
/// Security, routing and middleware then see the same ordered versions.
pub(crate) fn prepareRequestedVersions(
    req: &mut HttpRequest,
    options: Option<&VersioningOptions>,
) -> Result<(), String> {
    req.preparedVersion = None;
    if let Some(VersioningType::CustomExtractor(extractor)) = options.map(|o| &o.strategy) {
        let versions =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extractor.extract(req)))
                .map_err(|_| "version extractor panicked".to_owned())?;
        req.preparedVersion = Some((extractor.clone(), versions));
    }
    Ok(())
}
/// None means unsupported custom extractor, not the same as an empty version request.
pub fn getRequestedVersions(req: &HttpRequest, options: &VersioningOptions) -> Option<Vec<String>> {
    match &options.strategy {
        VersioningType::Uri | VersioningType::UriPrefix(_) => Some(Vec::new()),
        VersioningType::Header(header) => Some(req.headerValues(header).cloned().collect()),
        VersioningType::MediaType(key) => Some(
            getMediaTypeVersion(req.headerValues("accept").map(String::as_str), key)
                .into_iter()
                .collect(),
        ),
        VersioningType::Custom => None,
        VersioningType::CustomExtractor(extractor) => Some(match &req.preparedVersion {
            Some((prepared, versions)) if prepared == extractor => versions.clone(),
            _ => extractor.extract(req),
        }),
    }
}
/// Evaluate versions once per request. For an exclusion all requested versions must
/// be covered. A mixed neutral/versioned exclusion must not cover unrelated versions.
pub fn createRequestedVersionMatcher<'a>(
    req: &'a HttpRequest,
    options: Option<&'a VersioningOptions>,
) -> impl FnMut(&Option<Vec<Option<String>>>) -> bool + 'a {
    let mut requested = None;
    move |version| {
        let Some(options) = options.filter(|o| !o.strategy.is_uri()) else {
            return true;
        };
        let Some(versions) = version else {
            return true;
        };
        if versions.len() == 1 && versions[0].is_none() {
            return true;
        }
        let requested = requested.get_or_insert_with(|| getRequestedVersions(req, options));
        let Some(requested) = requested else {
            return false;
        };
        if requested.is_empty() {
            versions.iter().any(Option::is_none)
        } else {
            requested
                .iter()
                .all(|v| versions.iter().flatten().any(|x| x == v))
        }
    }
}
/// Native adapter route selection, shared by router and middleware inclusion.
pub fn matchesRequestedVersion(
    req: &HttpRequest,
    options: Option<&VersioningOptions>,
    version: &Option<Vec<Option<String>>>,
    unversionedMatches: bool,
) -> bool {
    let Some(options) = options.filter(|o| !o.strategy.is_uri()) else {
        return true;
    };
    let Some(versions) = version else {
        return unversionedMatches;
    };
    if versions.len() == 1 && versions[0].is_none() {
        return true;
    }
    getRequestedVersions(req, options).is_some_and(|requested| {
        if requested.is_empty() {
            versions.iter().any(Option::is_none)
        } else {
            requested
                .iter()
                .any(|v| versions.iter().flatten().any(|x| x == v))
        }
    })
}
#[derive(Clone)]
pub struct CompiledRoute {
    pub(crate) info: RouteInfo,
    pattern: RoutePattern,
    prefix: bool,
    caseSensitive: bool,
    pathOptions: crate::adapters::HttpSecurityRouteMatchingOptions,
}
impl CompiledRoute {
    pub fn new(info: RouteInfo) -> Result<Self, String> {
        // Bare string `forRoutes` covers children as well; an explicit method is exact.
        let prefix = info.method.is_none() && isStaticPath(&info.path);
        let pattern = RoutePattern::compile(&info.path)?;
        Ok(Self {
            info,
            pattern,
            prefix,
            caseSensitive: true,
            pathOptions: crate::adapters::HttpSecurityRouteMatchingOptions {
                ignoreTrailingSlash: true,
                maxParamLength: None,
            },
        })
    }
    pub fn withCaseSensitivity(mut self, caseSensitive: bool) -> Self {
        self.caseSensitive = caseSensitive;
        self
    }
    pub(crate) fn withPathOptions(
        mut self,
        options: crate::adapters::HttpSecurityRouteMatchingOptions,
    ) -> Self {
        self.pathOptions = options;
        self
    }
    pub fn routeInfo(&self) -> &RouteInfo {
        &self.info
    }
    /// A dynamic served path is itself a pattern, not a sample URL. Require
    /// language inclusion before expanding middleware onto it.
    pub fn coversPathPattern(&self, path: &str) -> bool {
        RoutePattern::compile(path).is_ok_and(|target| {
            self.pattern
                .coversWithSensitivity(&target, self.prefix, self.caseSensitive)
        })
    }
    pub fn matches(&self, req: &HttpRequest) -> Result<bool, String> {
        self.matchesMethod(req, false)
    }
    /// CSRF exclusions deliberately use exact, case-sensitive matching even
    /// when ordinary route/middleware matching is lenient.
    pub(crate) fn matchesSecurityExclusion(
        &self,
        path: &str,
        method: &str,
        max_param_length: Option<usize>,
    ) -> bool {
        (isRequestMethodAll(self.info.method.as_deref())
            || self.info.method.as_deref() == Some(method))
            && self
                .pattern
                .matchesExact(path, max_param_length)
                .is_ok_and(|matched| matched.is_some())
    }
    pub fn matchesMount(&self, req: &HttpRequest) -> Result<bool, String> {
        self.matchesMethod(req, true)
    }
    fn matchesMethod(&self, req: &HttpRequest, getCoversHead: bool) -> Result<bool, String> {
        let method = self.info.method.as_deref();
        let matchesMethod = isRequestMethodAll(method)
            || method == Some(req.method.as_str())
            || (getCoversHead && req.method == "HEAD" && method == Some("GET"));
        if !matchesMethod {
            return Ok(false);
        }
        if self
            .pattern
            .matchesWithOptions(
                &req.path,
                self.caseSensitive,
                self.pathOptions.ignoreTrailingSlash,
                self.pathOptions.maxParamLength,
            )?
            .is_some()
        {
            return Ok(true);
        }
        if self.prefix {
            return Ok(self
                .pattern
                .matchesStaticPrefix(&req.path, self.caseSensitive));
        }
        Ok(false)
    }
}
pub fn compileExcludedPath(mut info: RouteInfo) -> Result<CompiledRoute, String> {
    if info.method.is_none() {
        info.method = Some("ALL".into());
    }
    info.path =
        crate::router::legacy_route_converter::LegacyRouteConverter::tryConvert(&info.path, false);
    if info.path.len() > 1 {
        info.path = stripEndSlashes(&info.path).to_owned();
    }
    CompiledRoute::new(info)
}
pub fn mapToExcludeRoute(routes: Vec<RouteInfo>) -> Result<Vec<CompiledRoute>, String> {
    routes.into_iter().map(compileExcludedPath).collect()
}
pub fn isMiddlewareRouteExcluded(
    exclude: &[CompiledRoute],
    req: &HttpRequest,
) -> Result<bool, String> {
    Ok(isMiddlewareRouteExcludedWithVersion(exclude, req, None))
}
pub fn isMiddlewareRouteExcludedWithVersion(
    exclude: &[CompiledRoute],
    req: &HttpRequest,
    versioning: Option<&VersioningOptions>,
) -> bool {
    if exclude.is_empty() || !isSafeExclusionPath(&req.path) {
        return false;
    }
    let mut versionMatches = createRequestedVersionMatcher(req, versioning);
    exclude
        .iter()
        .any(|route| route.matches(req).unwrap_or(false) && versionMatches(&route.info.version))
}
