//! Native CORS policy. This is not authentication or CSRF protection.
use crate::{
    adapters::{AbstractHttpAdapter, HttpRequest, ResponseRef},
    exceptions::base_exception_filter::HttpError,
};
use std::collections::BTreeSet;

pub use nest_common::contracts::cors_options::{CorsOptions, CorsOrigins};
fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}
fn tokens(values: Vec<String>, upper: bool) -> Result<Vec<String>, String> {
    let mut result = BTreeSet::new();
    for value in values {
        if !token(&value) || value == "*" {
            return Err("invalid CORS method or header name".into());
        }
        result.insert(if upper {
            value.to_ascii_uppercase()
        } else {
            value.to_ascii_lowercase()
        });
    }
    Ok(result.into_iter().collect())
}
fn origin(value: &str) -> Result<String, String> {
    if value == "null" {
        Ok(value.to_owned())
    } else {
        super::cross_origin_protection::normalizeTrustedOrigin(value)
    }
}
#[derive(Clone)]
pub struct CorsPolicy(CorsOptions);
impl CorsPolicy {
    pub fn new(mut options: CorsOptions) -> Result<Self, String> {
        if options.credentials && matches!(options.origins, CorsOrigins::Any) {
            return Err("CORS credentials require an explicit origin allow-list".into());
        }
        if !(200..300).contains(&options.optionsSuccessStatus) {
            return Err("CORS preflight success status must be 2xx".into());
        }
        if let CorsOrigins::AllowList(list) = &mut options.origins {
            *list = list
                .iter()
                .map(|s| origin(s))
                .collect::<Result<BTreeSet<_>, _>>()?
                .into_iter()
                .collect();
        }
        options.methods = tokens(options.methods, true)?;
        options.allowedHeaders = options
            .allowedHeaders
            .map(|v| tokens(v, false))
            .transpose()?;
        options.exposedHeaders = tokens(options.exposedHeaders, false)?;
        Ok(Self(options))
    }
    /// Returns a preflight response status when core should terminate the request.
    /// A non-CORS OPTIONS request still goes through normal routing.
    pub fn apply(
        &self,
        adapter: &dyn AbstractHttpAdapter,
        req: &HttpRequest,
        res: &ResponseRef,
    ) -> Result<Option<u16>, HttpError> {
        let options = &self.0;
        let mut origins = req.headerValues("origin");
        let mut requested = req.headerValues("access-control-request-method");
        let request_method = requested.next();
        let preflight = req.method == "OPTIONS" && request_method.is_some();
        let set = |name: &str, value: &str| {
            adapter
                .setHeader(res, name, value)
                .map_err(HttpError::Unknown)
        };
        let vary = |name: &str| {
            adapter
                .appendHeader(res, "vary", name)
                .map_err(HttpError::Unknown)
        };
        // Even the absent/disallowed-origin response must vary when origin is selected dynamically.
        if !matches!(options.origins, CorsOrigins::Any) {
            vary("Origin")?;
        }
        if preflight {
            vary("Access-Control-Request-Method")?;
            vary("Access-Control-Request-Headers")?;
        }
        let Some(raw) = origins.next() else {
            return if preflight {
                Err(HttpError::new(400, "Missing preflight origin"))
            } else {
                Ok(None)
            };
        };
        if origins.next().is_some() || (preflight && requested.next().is_some()) {
            return Err(HttpError::new(400, "Invalid CORS headers"));
        }
        let normalized = origin(raw).map_err(|_| HttpError::new(400, "Invalid origin"))?;
        let allowed = match &options.origins {
            CorsOrigins::Any => "*",
            CorsOrigins::AllowList(list) if list.contains(&normalized) => raw.as_str(),
            _ => {
                return if preflight {
                    Err(HttpError::new(403, "CORS origin denied"))
                } else {
                    Ok(None)
                };
            }
        };
        if preflight {
            let method = request_method.expect("preflight method present");
            if !token(method) {
                return Err(HttpError::new(400, "Invalid preflight method"));
            }
            if !options.methods.iter().any(|m| m == method) {
                return Err(HttpError::new(403, "CORS method denied"));
            }
            let mut names = Vec::new();
            for field in req.headerValues("access-control-request-headers") {
                names.extend(field.split(',').map(|s| s.trim().to_owned()));
            }
            let names = tokens(names, false)
                .map_err(|_| HttpError::new(400, "Invalid preflight header names"))?;
            if options
                .allowedHeaders
                .as_ref()
                .is_some_and(|list| names.iter().any(|name| !list.contains(name)))
            {
                return Err(HttpError::new(403, "CORS headers denied"));
            }
            set("access-control-allow-methods", &options.methods.join(", "))?;
            let headers = options.allowedHeaders.as_ref().unwrap_or(&names);
            if !headers.is_empty() {
                set("access-control-allow-headers", &headers.join(", "))?;
            }
            if let Some(age) = options.maxAge {
                set("access-control-max-age", &age.to_string())?;
            }
        } else if !options.exposedHeaders.is_empty() {
            set(
                "access-control-expose-headers",
                &options.exposedHeaders.join(", "),
            )?;
        }
        set("access-control-allow-origin", allowed)?;
        if options.credentials {
            set("access-control-allow-credentials", "true")?;
        }
        Ok((preflight && !options.preflightContinue).then_some(options.optionsSuccessStatus))
    }
}
