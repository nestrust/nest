//! Rust port of upstream `adapters/middie/actix-middie.ts`.

use regex::Regex;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddieConfig {
    pub ignore_duplicate_slashes: bool,
    pub ignore_trailing_slash: bool,
    pub case_sensitive: bool,
    pub use_semicolon_delimiter: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiddieHook {
    OnError,
    OnSend,
    PreParsing,
    PreSerialization,
    OnRequest,
    OnResponse,
    OnTimeout,
    PreHandler,
    PreValidation,
}

impl MiddieHook {
    pub const fn has_payload(self) -> bool {
        matches!(
            self,
            Self::OnError | Self::OnSend | Self::PreParsing | Self::PreSerialization
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixMiddie {
    pub hook: MiddieHook,
    pub middlewares: Vec<(Option<String>, String)>,
}

impl Default for ActixMiddie {
    fn default() -> Self {
        Self {
            hook: MiddieHook::OnRequest,
            middlewares: Vec::new(),
        }
    }
}

impl ActixMiddie {
    pub fn use_middleware(
        &mut self,
        prefix: &str,
        path: Option<&str>,
        handler: impl Into<String>,
    ) -> &mut Self {
        let normalized = path.map(|path| {
            let suffix = if path == "/" && !prefix.is_empty() {
                ""
            } else {
                path
            };
            format!("{prefix}{suffix}")
        });
        self.middlewares.push((normalized, handler.into()));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddieRequest {
    pub url: String,
    pub original_url: Option<String>,
}

impl MiddieRequest {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            original_url: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddieResponse {
    pub finished: bool,
    pub writable_ended: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddieCompleted {
    pub err: Option<String>,
    pub executed: Vec<String>,
}

#[derive(Debug, Clone)]
struct MiddlewareEntry<TCtx> {
    regexp: Option<Regex>,
    prefix: Option<String>,
    handler: String,
    _ctx: std::marker::PhantomData<TCtx>,
}

#[derive(Debug, Clone)]
pub struct MiddieEngine<TCtx = ()> {
    middlewares: Vec<MiddlewareEntry<TCtx>>,
    initial_config: MiddieConfig,
}

impl<TCtx> MiddieEngine<TCtx> {
    pub fn new(initial_config: MiddieConfig) -> Self {
        Self {
            middlewares: Vec::new(),
            initial_config,
        }
    }

    pub fn use_handler(&mut self, handler: impl Into<String>) -> &mut Self {
        self.middlewares.push(MiddlewareEntry {
            regexp: None,
            prefix: None,
            handler: handler.into(),
            _ctx: std::marker::PhantomData,
        });
        self
    }

    pub fn use_path(&mut self, url: &str, handler: impl Into<String>) -> &mut Self {
        let prefix = sanitize_prefix_url(url);
        let regexp = prefix_to_regex(&prefix);
        self.middlewares.push(MiddlewareEntry {
            regexp: Some(regexp),
            prefix: Some(prefix),
            handler: handler.into(),
            _ctx: std::marker::PhantomData,
        });
        self
    }

    pub fn run(
        &self,
        req: &mut MiddieRequest,
        res: &mut MiddieResponse,
        _ctx: TCtx,
    ) -> MiddieCompleted {
        if self.middlewares.is_empty() {
            return MiddieCompleted::default();
        }

        req.original_url = Some(req.url.clone());
        let url = sanitize_url(&req.url);
        let mut completed = MiddieCompleted::default();

        for middleware in &self.middlewares {
            if res.finished || res.writable_ended {
                break;
            }

            req.url = req.original_url.clone().unwrap_or_default();

            if let Some(regexp) = middleware.regexp.as_ref() {
                let decoded_url = self.decoded_url_for_match(&url);
                if let Some(mat) = regexp.find(&decoded_url) {
                    let matched = mat.as_str();
                    req.url = strip_middleware_prefix(
                        req.original_url.as_deref().unwrap_or_default(),
                        middleware.prefix.as_deref().unwrap_or(matched),
                    );
                    completed.executed.push(middleware.handler.clone());
                }
            } else {
                completed.executed.push(middleware.handler.clone());
            }
        }

        req.url = req.original_url.clone().unwrap_or_default();
        completed
    }

    fn decoded_url_for_match(&self, url: &str) -> String {
        let mut sanitized = url.to_owned();

        if self.initial_config.ignore_duplicate_slashes {
            sanitized = remove_duplicate_slashes(&sanitized);
        }

        if self.initial_config.ignore_trailing_slash {
            sanitized = trim_last_slash(&sanitized);
        }

        if !self.initial_config.case_sensitive {
            sanitized = sanitized.to_lowercase();
        }

        safe_decode_uri(&sanitized, self.initial_config.use_semicolon_delimiter)
    }
}

fn prefix_to_regex(prefix: &str) -> Regex {
    if prefix.is_empty() {
        return Regex::new(r"^").expect("empty middie regex");
    }

    let mut pattern = String::from("^");
    for segment in prefix.split('/') {
        if segment.is_empty() {
            continue;
        }
        pattern.push('/');
        if segment.starts_with(':') || segment.starts_with('{') || segment == "*" {
            pattern.push_str("[^/]+");
        } else if segment == "*path" || segment == "{*path}" {
            pattern.push_str(".*");
        } else {
            pattern.push_str(&regex::escape(segment));
        }
    }
    pattern.push_str("(?:/|$)");
    Regex::new(&pattern).expect("generated middie regex")
}

fn strip_middleware_prefix(original_url: &str, matched_prefix: &str) -> String {
    let path_end = original_url.find(['?', '#']).unwrap_or(original_url.len());
    let (path, suffix) = original_url.split_at(path_end);
    let trimmed = if let Some(rest) = path.strip_prefix(matched_prefix) {
        rest
    } else {
        path
    };
    let mut next_url = if trimmed.starts_with('/') {
        trimmed.to_owned()
    } else {
        format!("/{trimmed}")
    };
    next_url.push_str(suffix);
    next_url
}

fn sanitize_url(url: &str) -> String {
    let end = url.find(['?', '#']).unwrap_or(url.len());
    url[..end].to_owned()
}

fn sanitize_prefix_url(url: &str) -> String {
    if url == "/" {
        String::new()
    } else if let Some(stripped) = url.strip_suffix('/') {
        stripped.to_owned()
    } else {
        url.to_owned()
    }
}

fn remove_duplicate_slashes(path: &str) -> String {
    let mut output = String::with_capacity(path.len());
    let mut previous_was_slash = false;
    for ch in path.chars() {
        if ch == '/' {
            if !previous_was_slash {
                output.push(ch);
            }
            previous_was_slash = true;
        } else {
            output.push(ch);
            previous_was_slash = false;
        }
    }
    output
}

fn trim_last_slash(path: &str) -> String {
    if path.len() > 1 && path.ends_with('/') {
        path[..path.len() - 1].to_owned()
    } else {
        path.to_owned()
    }
}

fn safe_decode_uri(url: &str, use_semicolon_delimiter: bool) -> String {
    let bytes = url.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if !use_semicolon_delimiter && bytes[i] == b';' {
            break;
        }
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex_value(bytes[i + 1]), hex_value(bytes[i + 2]))
        {
            output.push(high * 16 + low);
            i += 3;
            continue;
        }
        output.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(output).unwrap_or_else(|_| url.to_owned())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
