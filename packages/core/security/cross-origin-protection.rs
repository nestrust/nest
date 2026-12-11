use crate::{
    adapters::{AbstractHttpAdapter, HttpRequest, HttpSecurityRouteMatchingOptions},
    exceptions::base_exception_filter::HttpError,
};
use std::collections::HashSet;
#[derive(Clone, Debug, Default)]
pub struct CrossOriginRequestInfo {
    pub method: String,
    pub secFetchSite: Option<String>,
    pub origin: Option<String>,
    pub host: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossOriginAllowedReason {
    SafeMethod,
    SameOrigin,
    OriginMatchesHost,
    NoBrowserHeaders,
    TrustedOrigin,
    Excluded,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossOriginDeniedReason {
    CrossOriginSecFetchSite,
    CrossOriginOriginHeader,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossOriginDecision {
    Allowed(CrossOriginAllowedReason),
    Denied(CrossOriginDeniedReason),
}
#[derive(Default)]
pub struct CrossOriginExemptions<'a> {
    pub trustedOrigins: Option<&'a HashSet<String>>,
    pub isExcluded: Option<&'a dyn Fn() -> bool>,
}
pub fn evaluateCrossOriginRequest(
    request: &CrossOriginRequestInfo,
    exemptions: CrossOriginExemptions<'_>,
) -> CrossOriginDecision {
    use CrossOriginAllowedReason::*;
    use CrossOriginDecision::*;
    use CrossOriginDeniedReason::*;
    if matches!(request.method.as_str(), "GET" | "HEAD" | "OPTIONS") {
        return Allowed(SafeMethod);
    }
    if let Some(site) = request.secFetchSite.as_deref() {
        if ["same-origin", "none"].contains(&site) {
            return Allowed(SameOrigin);
        }
        return exemptOr(request, exemptions, CrossOriginSecFetchSite);
    }
    let Some(origin) = request.origin.as_deref() else {
        return Allowed(NoBrowserHeaders);
    };
    if request
        .host
        .as_deref()
        .is_some_and(|host| originMatchesHost(origin, host))
    {
        return Allowed(OriginMatchesHost);
    }
    exemptOr(request, exemptions, CrossOriginOriginHeader)
}
fn exemptOr(
    req: &CrossOriginRequestInfo,
    exemptions: CrossOriginExemptions<'_>,
    reason: CrossOriginDeniedReason,
) -> CrossOriginDecision {
    if exemptions.isExcluded.is_some_and(|f| f()) {
        return CrossOriginDecision::Allowed(CrossOriginAllowedReason::Excluded);
    }
    if let Some(origin) = req
        .origin
        .as_deref()
        .and_then(|origin| normalizeTrustedOrigin(origin).ok())
        && exemptions
            .trustedOrigins
            .is_some_and(|s| s.contains(&origin))
    {
        return CrossOriginDecision::Allowed(CrossOriginAllowedReason::TrustedOrigin);
    }
    CrossOriginDecision::Denied(reason)
}
// Conservative ASCII HTTP(S) authority parser. Reject ambiguous encodings and credentials.
fn authority(s: &str) -> Option<(String, Option<u16>)> {
    if s.is_empty()
        || s.bytes()
            .any(|b| !b.is_ascii_graphic() || b"@%/?#\\,*".contains(&b))
    {
        return None;
    }
    let (host, port) = if let Some(rest) = s.strip_prefix('[') {
        let (ip, tail) = rest.split_once(']')?;
        let parsed = ip.parse::<std::net::Ipv6Addr>().ok()?;
        let port = if tail.is_empty() {
            None
        } else {
            Some(tail.strip_prefix(':')?)
        };
        (format!("[{parsed}]"), port)
    } else {
        let (h, p) = s.split_once(':').map_or((s, None), |(h, p)| (h, Some(p)));
        if h.is_empty()
            || h.len() > 253
            || h.strip_suffix('.').unwrap_or(h).split('.').any(|l| {
                l.is_empty()
                    || l.len() > 63
                    || l.starts_with('-')
                    || l.ends_with('-')
                    || !l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
        {
            return None;
        }
        (h.to_ascii_lowercase(), p)
    };
    let port = match port {
        None => None,
        Some(p) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => Some(p.parse().ok()?),
        _ => return None,
    };
    Some((host, port))
}
fn default_port(scheme: &str) -> Option<u16> {
    match scheme {
        "http" => Some(80),
        "https" => Some(443),
        _ => None,
    }
}
pub fn normalizeTrustedOrigin(origin: &str) -> Result<String, String> {
    let (scheme, host) = origin.split_once("://").ok_or("invalid trusted origin")?;
    let scheme = scheme.to_ascii_lowercase();
    let default = default_port(&scheme).ok_or("only http/https origins supported")?;
    let (h, p) = authority(host).ok_or("invalid trusted origin authority")?;
    Ok(match p {
        Some(p) if p != default => format!("{scheme}://{h}:{p}"),
        _ => format!("{scheme}://{h}"),
    })
}
fn originMatchesHost(origin: &str, host: &str) -> bool {
    let Ok(origin) = normalizeTrustedOrigin(origin) else {
        return false;
    };
    let Some((scheme, origin)) = origin.split_once("://") else {
        return false;
    };
    let Some((oh, op)) = authority(origin) else {
        return false;
    };
    let Some((rh, rp)) = authority(host) else {
        return false;
    };
    oh == rh && op.or_else(|| default_port(scheme)) == rp.or_else(|| default_port(scheme))
}
pub use nest_common::contracts::csrf_options::{CsrfProtectionOptions, ExcludePredicate};
#[derive(Clone)]
pub struct CrossOriginProtection {
    trustedOrigins: HashSet<String>,
    excludePredicate: Option<ExcludePredicate>,
    excludedRoutes: Vec<crate::middleware::utils::CompiledRoute>,
}
impl CrossOriginProtection {
    pub fn new(options: CsrfProtectionOptions) -> Result<Self, String> {
        let trustedOrigins = options
            .trustedOrigins
            .iter()
            .map(|s| normalizeTrustedOrigin(s))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            trustedOrigins,
            excludePredicate: options.exclude,
            excludedRoutes: vec![],
        })
    }
    /// Compile concrete served-path exclusions; callback and list are mutually exclusive.
    pub fn resolveExclusions(
        mut self,
        routes: Vec<crate::middleware::routes_mapper::RouteInfo>,
    ) -> Result<Self, String> {
        if self.excludePredicate.is_some() && !routes.is_empty() {
            return Err("CSRF exclusion predicate and route list are mutually exclusive".into());
        }
        for route in &routes {
            if let Some(method) = route.method.as_deref()
                && !crate::router::utils::isRequestMethodAll(Some(method))
                && (method.is_empty()
                    || !method.bytes().all(|b| {
                        b.is_ascii_uppercase()
                            || b.is_ascii_digit()
                            || b"!#$%&'*+-.^_`|~".contains(&b)
                    }))
            {
                return Err(format!("invalid CSRF exclusion method {method:?}"));
            }
        }
        self.excludedRoutes = crate::middleware::utils::mapToExcludeRoute(routes)?;
        Ok(self)
    }
    fn readHeader(request: &HttpRequest, name: &str) -> Option<String> {
        let mut values = request
            .headers
            .iter()
            .filter(|(key, _)| key.eq_ignore_ascii_case(name))
            .flat_map(|(_, values)| values.iter())
            .peekable();
        values.peek()?;
        Some(values.map(String::as_str).collect::<Vec<_>>().join(", "))
    }
    fn isExcluded(
        &self,
        request: &HttpRequest,
        method: &str,
        path: &str,
        versioning: Option<&crate::application_config::VersioningOptions>,
        matching: HttpSecurityRouteMatchingOptions,
    ) -> bool {
        use crate::middleware::utils::{
            createRequestedVersionMatcher, isSafeExclusionPath, stripEndSlashes,
        };
        if let Some(predicate) = &self.excludePredicate {
            return predicate(request);
        }
        if self.excludedRoutes.is_empty() || !isSafeExclusionPath(path) {
            return false;
        }
        let pathname = path.split('?').next().unwrap_or(path);
        let mut versionMatches = createRequestedVersionMatcher(request, versioning);
        let mut excluded = |path: &str| {
            self.excludedRoutes.iter().any(|route| {
                (versioning.is_some() || route.routeInfo().version.is_none())
                    && route.matchesSecurityExclusion(path, method, matching.maxParamLength)
                    && versionMatches(&route.routeInfo().version)
            })
        };
        // A router can normalize /x/ to /x; require both paths to be covered
        // to avoid a wildcard exemption reaching an unrelated endpoint.
        excluded(pathname)
            && (!matching.ignoreTrailingSlash
                || pathname.len() <= 1
                || !pathname.ends_with('/')
                || excluded(stripEndSlashes(pathname)))
    }
    pub fn check(&self, request: &HttpRequest) -> Option<HttpError> {
        self.checkWithVersioning(request, None)
    }
    pub fn checkWithVersioning(
        &self,
        request: &HttpRequest,
        versioning: Option<&crate::application_config::VersioningOptions>,
    ) -> Option<HttpError> {
        self.checkRequest(
            request,
            &request.method,
            &request.path,
            versioning,
            Default::default(),
        )
    }
    pub fn checkForAdapter(
        &self,
        adapter: &dyn AbstractHttpAdapter,
        request: &HttpRequest,
        versioning: Option<&crate::application_config::VersioningOptions>,
    ) -> Option<HttpError> {
        let method = adapter.getRequestMethod(request);
        let path = adapter.getRequestUrl(request);
        self.checkRequest(
            request,
            &method,
            &path,
            versioning,
            adapter.getSecurityRouteMatchingOptions(),
        )
    }
    fn checkRequest(
        &self,
        request: &HttpRequest,
        method: &str,
        path: &str,
        versioning: Option<&crate::application_config::VersioningOptions>,
        matching: HttpSecurityRouteMatchingOptions,
    ) -> Option<HttpError> {
        let read = |name: &str| Self::readHeader(request, name);
        let info = CrossOriginRequestInfo {
            method: method.to_owned(),
            secFetchSite: read("sec-fetch-site"),
            origin: read("origin"),
            host: read(":authority").or_else(|| read("host")),
        };
        let exclude = || self.isExcluded(request, method, path, versioning, matching);
        match evaluateCrossOriginRequest(
            &info,
            CrossOriginExemptions {
                trustedOrigins: Some(&self.trustedOrigins),
                isExcluded: Some(&exclude),
            },
        ) {
            CrossOriginDecision::Allowed(_) => None,
            CrossOriginDecision::Denied(reason) => Some(HttpError::new(
                403,
                match reason {
                    CrossOriginDeniedReason::CrossOriginSecFetchSite => {
                        "Cross-origin request detected from Sec-Fetch-Site header"
                    }
                    CrossOriginDeniedReason::CrossOriginOriginHeader => {
                        "Cross-origin request detected, and/or browser is out of date: Sec-Fetch-Site is missing, and Origin does not match Host"
                    }
                },
            )),
        }
    }
}

#[cfg(test)]
#[path = "../unit_tests/security/upstream_exclusion_contracts.rs"]
mod upstream_exclusion_contracts;
