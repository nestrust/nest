use crate::adapters::HttpValue;
use std::collections::{BTreeMap, HashSet};
type Options = BTreeMap<String, HttpValue>;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolvedSecurityHeaders {
    pub headers: Vec<(String, String)>,
    pub removeHeaders: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecurityHeadersConfigurationError(pub String);
impl std::fmt::Display for SecurityHeadersConfigurationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid security headers configuration: {}", self.0)
    }
}
impl std::error::Error for SecurityHeadersConfigurationError {}
type R<T> = Result<T, SecurityHeadersConfigurationError>;
fn fail<T>(s: impl Into<String>) -> R<T> {
    Err(SecurityHeadersConfigurationError(s.into()))
}
pub const DEFAULT_CONTENT_SECURITY_POLICY_DIRECTIVES: &[(&str, &[&str])] = &[
    ("default-src", &["'self'"]),
    ("base-uri", &["'self'"]),
    ("font-src", &["'self'", "https:", "data:"]),
    ("form-action", &["'self'"]),
    ("frame-ancestors", &["'self'"]),
    ("img-src", &["'self'", "data:"]),
    ("object-src", &["'none'"]),
    ("script-src", &["'self'"]),
    ("script-src-attr", &["'none'"]),
    ("style-src", &["'self'", "https:", "'unsafe-inline'"]),
    ("upgrade-insecure-requests", &[]),
];
const OPTION_KEYS: &[(&str, &[&str], bool)] = &[
    (
        "contentSecurityPolicy",
        &["directives", "reportOnly", "useDefaults"],
        true,
    ),
    ("crossOriginEmbedderPolicy", &["policy"], false),
    ("crossOriginOpenerPolicy", &["policy"], true),
    ("crossOriginResourcePolicy", &["policy"], true),
    ("originAgentCluster", &[], true),
    ("referrerPolicy", &["policy"], true),
    (
        "strictTransportSecurity",
        &["maxAge", "includeSubDomains", "preload"],
        true,
    ),
    ("xContentTypeOptions", &[], true),
    ("xDnsPrefetchControl", &["allow"], true),
    ("xDownloadOptions", &[], true),
    ("xFrameOptions", &["action"], true),
    (
        "xPermittedCrossDomainPolicies",
        &["permittedPolicies"],
        true,
    ),
    ("xPoweredBy", &[], true),
    ("xXssProtection", &[], true),
];
fn readOption(options: &Options, name: &str, keys: &[&str], enabled: bool) -> R<Option<Options>> {
    match options.get(name) {
        None => Ok(enabled.then(Options::new)),
        Some(HttpValue::Bool(b)) => Ok(b.then(Options::new)),
        Some(HttpValue::Object(m)) if !keys.is_empty() => {
            if let Some(k) = m.keys().find(|k| !keys.contains(&k.as_str())) {
                return fail(format!("unknown option {name}.{k}"));
            }
            Ok(Some(m.clone()))
        }
        _ => fail(format!("invalid option {name}")),
    }
}
fn readBoolean(m: &Options, key: &str, fallback: bool) -> R<bool> {
    match m.get(key) {
        None => Ok(fallback),
        Some(HttpValue::Bool(b)) => Ok(*b),
        _ => fail(format!("{key} must be boolean")),
    }
}
fn pick(value: Option<&HttpValue>, allowed: &[&str], fallback: &str) -> R<String> {
    match value {
        None => Ok(fallback.into()),
        Some(HttpValue::String(s)) if allowed.contains(&s.as_str()) => Ok(s.clone()),
        _ => fail(format!("expected one of {allowed:?}")),
    }
}
fn normalizeDirectiveName(raw: &str) -> R<String> {
    let mut s = String::new();
    for c in raw.chars() {
        if c.is_ascii_uppercase() {
            s.push('-');
            s.push(c.to_ascii_lowercase());
        } else if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' {
            s.push(c)
        } else {
            return fail(format!("invalid directive {raw}"));
        }
    }
    if !s.starts_with(|c: char| c.is_ascii_lowercase()) || s.ends_with('-') || s.contains("--") {
        return fail(format!("invalid directive {raw}"));
    }
    Ok(s)
}
fn normalizeDirectiveValue(name: &str, value: &HttpValue) -> R<Option<Vec<String>>> {
    let values = match value {
        HttpValue::Null | HttpValue::Bool(false) => return Ok(None),
        HttpValue::Bool(true) => vec![],
        HttpValue::String(s) => vec![s.clone()],
        HttpValue::Array(v) => v
            .iter()
            .map(|x| {
                if let HttpValue::String(s) = x {
                    Ok(s.clone())
                } else {
                    fail(format!("invalid directive value {name}"))
                }
            })
            .collect::<R<Vec<_>>>()?,
        _ => return fail(format!("invalid directive value {name}")),
    };
    let mut result = vec![];
    for s in values {
        if s.trim().is_empty()
            || s.bytes()
                .any(|b| !(32..=126).contains(&b) || b == b';' || b == b',')
        {
            return fail(format!("invalid CSP source for {name}"));
        }
        for token in s.split_ascii_whitespace() {
            let t = token.to_ascii_lowercase();
            if [
                "self",
                "none",
                "strict-dynamic",
                "report-sample",
                "inline-speculation-rules",
                "unsafe-inline",
                "unsafe-eval",
                "unsafe-hashes",
                "wasm-unsafe-eval",
                "unsafe-allow-redirects",
            ]
            .contains(&t.as_str())
                || ["nonce-", "sha256-", "sha384-", "sha512-"]
                    .iter()
                    .any(|p| t.starts_with(p))
            {
                return fail(format!("unquoted CSP source {token}"));
            }
        }
        result.push(s.trim().into());
    }
    Ok(Some(result))
}
pub fn serializeContentSecurityPolicy(options: &Options) -> R<String> {
    let mut result: Vec<(String, Vec<String>)> = vec![];
    if readBoolean(options, "useDefaults", true)? {
        result.extend(
            DEFAULT_CONTENT_SECURITY_POLICY_DIRECTIVES
                .iter()
                .map(|(k, v)| (k.to_string(), v.iter().map(|x| x.to_string()).collect())),
        );
    }
    let mut removed = HashSet::new();
    let mut seen = HashSet::new();
    if let Some(value) = options.get("directives") {
        let HttpValue::Object(m) = value else {
            return fail("directives must be object");
        };
        for (k, v) in m {
            let name = normalizeDirectiveName(k)?;
            if !seen.insert(name.clone()) {
                return fail(format!("duplicate CSP directive {name}"));
            }
            match normalizeDirectiveValue(&name, v)? {
                None => {
                    removed.insert(name.clone());
                    result.retain(|(n, _)| n != &name);
                }
                Some(values) => {
                    if let Some((_, old)) = result.iter_mut().find(|(n, _)| n == &name) {
                        *old = values;
                    } else {
                        result.push((name, values));
                    }
                }
            }
        }
    }
    if result.is_empty()
        || (!result.iter().any(|(k, _)| k == "default-src") && !removed.contains("default-src"))
    {
        return fail("CSP requires default-src or explicit removal, and at least one directive");
    }
    Ok(result
        .into_iter()
        .map(|(n, v)| {
            if v.is_empty() {
                n
            } else {
                format!("{n} {}", v.join(" "))
            }
        })
        .collect::<Vec<_>>()
        .join(";"))
}
fn resolveReferrerPolicy(value: Option<&HttpValue>) -> R<String> {
    let Some(value) = value else {
        return Ok("no-referrer".into());
    };
    let items = if let HttpValue::Array(v) = value {
        v.clone()
    } else {
        vec![value.clone()]
    };
    if items.is_empty() {
        return fail("empty referrer policy");
    }
    let mut result = vec![];
    for v in items {
        let s = pick(
            Some(&v),
            &[
                "",
                "no-referrer",
                "no-referrer-when-downgrade",
                "same-origin",
                "origin",
                "strict-origin",
                "origin-when-cross-origin",
                "strict-origin-when-cross-origin",
                "unsafe-url",
            ],
            "",
        )?;
        if result.contains(&s) {
            return fail("duplicate referrer policy");
        }
        result.push(s);
    }
    Ok(result.join(","))
}
fn resolveHsts(option: &Options) -> R<String> {
    let age = match option.get("maxAge") {
        None => 31536000.,
        Some(HttpValue::Number(n)) if n.is_finite() && *n >= 0. && *n <= 9007199254740991. => {
            n.floor()
        }
        _ => return fail("invalid HSTS maxAge"),
    };
    let mut s = format!("max-age={age:.0}");
    if readBoolean(option, "includeSubDomains", true)? {
        s.push_str("; includeSubDomains");
    }
    if readBoolean(option, "preload", false)? {
        s.push_str("; preload");
    }
    Ok(s)
}
pub fn resolveSecurityHeaders(options: &Options) -> R<ResolvedSecurityHeaders> {
    for name in options.keys() {
        if !OPTION_KEYS.iter().any(|(k, _, _)| k == name) {
            let replacement = match name.as_str() {
                "dnsPrefetchControl" => Some("xDnsPrefetchControl"),
                "frameguard" => Some("xFrameOptions"),
                "hidePoweredBy" => Some("xPoweredBy"),
                "hsts" => Some("strictTransportSecurity"),
                "ieNoOpen" => Some("xDownloadOptions"),
                "noSniff" => Some("xContentTypeOptions"),
                "permittedCrossDomainPolicies" => Some("xPermittedCrossDomainPolicies"),
                "xssFilter" => Some("xXssProtection"),
                _ => None,
            };
            return fail(match replacement {
                Some(current) => {
                    format!("unknown option {name} (helmet's legacy name, use {current})")
                }
                None => format!("unknown option {name}"),
            });
        }
    }
    let mut result = ResolvedSecurityHeaders::default();
    for (name, keys, enabled) in OPTION_KEYS {
        let Some(m) = readOption(options, name, keys, *enabled)? else {
            continue;
        };
        let (header, value) = match *name {
            "contentSecurityPolicy" => (
                if readBoolean(&m, "reportOnly", false)? {
                    "Content-Security-Policy-Report-Only"
                } else {
                    "Content-Security-Policy"
                },
                serializeContentSecurityPolicy(&m)?,
            ),
            "crossOriginEmbedderPolicy" => (
                "Cross-Origin-Embedder-Policy",
                pick(
                    m.get("policy"),
                    &["require-corp", "credentialless", "unsafe-none"],
                    "require-corp",
                )?,
            ),
            "crossOriginOpenerPolicy" => (
                "Cross-Origin-Opener-Policy",
                pick(
                    m.get("policy"),
                    &[
                        "same-origin",
                        "same-origin-allow-popups",
                        "noopener-allow-popups",
                        "unsafe-none",
                    ],
                    "same-origin",
                )?,
            ),
            "crossOriginResourcePolicy" => (
                "Cross-Origin-Resource-Policy",
                pick(
                    m.get("policy"),
                    &["same-origin", "same-site", "cross-origin"],
                    "same-origin",
                )?,
            ),
            "originAgentCluster" => ("Origin-Agent-Cluster", "?1".into()),
            "referrerPolicy" => ("Referrer-Policy", resolveReferrerPolicy(m.get("policy"))?),
            "strictTransportSecurity" => ("Strict-Transport-Security", resolveHsts(&m)?),
            "xContentTypeOptions" => ("X-Content-Type-Options", "nosniff".into()),
            "xDnsPrefetchControl" => (
                "X-DNS-Prefetch-Control",
                if readBoolean(&m, "allow", false)? {
                    "on"
                } else {
                    "off"
                }
                .into(),
            ),
            "xDownloadOptions" => ("X-Download-Options", "noopen".into()),
            "xFrameOptions" => {
                let value = m.get("action").map(|v| match v {
                    HttpValue::String(s) => HttpValue::String(s.to_ascii_lowercase()),
                    v => v.clone(),
                });
                (
                    "X-Frame-Options",
                    pick(value.as_ref(), &["deny", "sameorigin"], "sameorigin")?
                        .to_ascii_uppercase(),
                )
            }
            "xPermittedCrossDomainPolicies" => (
                "X-Permitted-Cross-Domain-Policies",
                pick(
                    m.get("permittedPolicies"),
                    &["none", "master-only", "by-content-type", "all"],
                    "none",
                )?,
            ),
            "xPoweredBy" => {
                result.removeHeaders.push("X-Powered-By".into());
                continue;
            }
            "xXssProtection" => ("X-XSS-Protection", "0".into()),
            _ => return fail("unknown option"),
        };
        result.headers.push((header.into(), value));
    }
    Ok(result)
}
