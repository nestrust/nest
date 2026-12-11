//! Port map for upstream `src/throttler.guard.ts`.

use std::collections::HashMap;

use thiserror::Error;

use crate::hash::sha256;
use crate::interfaces::{
    ThrottlerLimitDetail, ThrottlerModuleOptions, ThrottlerOptions, ThrottlerStorage,
};
use crate::throttler_decorator::ThrottlerMetadata;
use crate::throttler_exception::{ThrottlerException, throttlerMessage};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HttpRequest {
    pub ip: String,
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HttpResponse {
    pub headers: HashMap<String, String>,
}

impl HttpResponse {
    pub fn header(&mut self, key: impl Into<String>, value: impl ToString) {
        self.headers.insert(key.into(), value.to_string());
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExecutionContext {
    pub className: String,
    pub handlerName: String,
    pub req: HttpRequest,
    pub res: HttpResponse,
    pub handlerMetadata: ThrottlerMetadata,
    pub classMetadata: ThrottlerMetadata,
}

impl ExecutionContext {
    pub fn new(
        className: impl Into<String>,
        handlerName: impl Into<String>,
        ip: impl Into<String>,
    ) -> Self {
        Self {
            className: className.into(),
            handlerName: handlerName.into(),
            req: HttpRequest {
                ip: ip.into(),
                headers: HashMap::new(),
            },
            res: HttpResponse::default(),
            handlerMetadata: ThrottlerMetadata::default(),
            classMetadata: ThrottlerMetadata::default(),
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ThrottlerGuardError {
    #[error("{0}")]
    Exception(String),
}

impl From<ThrottlerException> for ThrottlerGuardError {
    fn from(value: ThrottlerException) -> Self {
        Self::Exception(value.message)
    }
}

#[derive(Debug, Clone, Default)]
pub struct CommonOptions {
    pub skipIf: bool,
    pub ignoreUserAgents: Option<Vec<regex::Regex>>,
    pub getTracker: Option<String>,
    pub generateKey: Option<String>,
    pub setHeaders: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct ThrottlerGuard {
    pub headerPrefix: String,
    pub errorMessage: String,
    pub options: ThrottlerModuleOptions,
    pub throttlers: Vec<ThrottlerOptions>,
    pub commonOptions: CommonOptions,
}

impl ThrottlerGuard {
    pub fn new(options: ThrottlerModuleOptions) -> Self {
        Self {
            headerPrefix: "X-RateLimit".to_string(),
            errorMessage: throttlerMessage.to_string(),
            options,
            throttlers: Vec::new(),
            commonOptions: CommonOptions::default(),
        }
    }

    pub fn onModuleInit(&mut self) {
        let mut throttlers = self.options.throttlers();
        throttlers.sort_by(|first, second| first.ttl.cmp(&second.ttl));
        self.throttlers = throttlers
            .into_iter()
            .map(|mut opt| {
                opt.name.get_or_insert_with(|| "default".to_string());
                opt
            })
            .collect();

        self.commonOptions = self
            .options
            .object_options()
            .map(|options| CommonOptions {
                skipIf: options.skipIf,
                ignoreUserAgents: options.ignoreUserAgents.clone(),
                getTracker: options.getTracker.clone(),
                generateKey: options.generateKey.clone(),
                setHeaders: options.setHeaders,
            })
            .unwrap_or_default();
    }

    pub fn canActivate<S: ThrottlerStorage>(
        &self,
        context: &mut ExecutionContext,
        storageService: &mut S,
    ) -> Result<bool, ThrottlerGuardError> {
        if self.shouldSkip(context) {
            return Ok(true);
        }
        let mut continues = Vec::new();
        let metadata = ThrottlerMetadata::merge_override(
            Some(&context.handlerMetadata),
            Some(&context.classMetadata),
        );

        for namedThrottler in &self.throttlers {
            let throttler_name = namedThrottler.normalized_name();
            let skip = metadata
                .skips
                .get(&throttler_name)
                .copied()
                .unwrap_or(false);
            if skip || namedThrottler.skipIf || self.commonOptions.skipIf {
                continues.push(true);
                continue;
            }

            let limit = metadata
                .limits
                .get(&throttler_name)
                .copied()
                .unwrap_or(namedThrottler.limit);
            let ttl = metadata
                .ttls
                .get(&throttler_name)
                .copied()
                .unwrap_or(namedThrottler.ttl);
            let blockDuration = metadata
                .blockDurations
                .get(&throttler_name)
                .copied()
                .or(namedThrottler.blockDuration)
                .unwrap_or(ttl);

            continues.push(self.handleRequest(
                context,
                storageService,
                limit,
                ttl,
                namedThrottler,
                blockDuration,
            )?);
        }

        Ok(continues.into_iter().all(|cont| cont))
    }

    pub fn shouldSkip(&self, _context: &ExecutionContext) -> bool {
        false
    }

    pub fn handleRequest<S: ThrottlerStorage>(
        &self,
        context: &mut ExecutionContext,
        storageService: &mut S,
        limit: u64,
        ttl: u64,
        throttler: &ThrottlerOptions,
        blockDuration: u64,
    ) -> Result<bool, ThrottlerGuardError> {
        let ignoreUserAgents = throttler
            .ignoreUserAgents
            .as_ref()
            .or(self.commonOptions.ignoreUserAgents.as_ref());
        if let Some(patterns) = ignoreUserAgents {
            if let Some(user_agent) = context.req.headers.get("user-agent") {
                if patterns.iter().any(|pattern| pattern.is_match(user_agent)) {
                    return Ok(true);
                }
            }
        }

        let tracker = self.getTracker(&context.req, context);
        let throttler_name = throttler.normalized_name();
        let key = self.generateKey(context, &tracker, &throttler_name);
        let record = storageService.increment(&key, ttl, limit, blockDuration, &throttler_name);
        let suffix = if throttler_name == "default" {
            String::new()
        } else {
            format!("-{}", throttler_name)
        };
        let setHeaders = throttler
            .setHeaders
            .or(self.commonOptions.setHeaders)
            .unwrap_or(true);

        if record.isBlocked {
            if setHeaders {
                context
                    .res
                    .header(format!("Retry-After{}", suffix), record.timeToBlockExpire);
            }
            let detail = ThrottlerLimitDetail::from_record(record, ttl, limit, key, tracker);
            return self.throwThrottlingException(context, detail);
        }

        if setHeaders {
            context
                .res
                .header(format!("{}-Limit{}", self.headerPrefix, suffix), limit);
            context.res.header(
                format!("{}-Remaining{}", self.headerPrefix, suffix),
                limit.saturating_sub(record.totalHits),
            );
            context.res.header(
                format!("{}-Reset{}", self.headerPrefix, suffix),
                record.timeToExpire,
            );
        }

        Ok(true)
    }

    pub fn getTracker(&self, req: &HttpRequest, _context: &ExecutionContext) -> String {
        req.ip.clone()
    }

    pub fn generateKey(&self, context: &ExecutionContext, suffix: &str, name: &str) -> String {
        let prefix = format!("{}-{}-{}", context.className, context.handlerName, name);
        sha256(format!("{}-{}", prefix, suffix))
    }

    pub fn throwThrottlingException<T>(
        &self,
        context: &ExecutionContext,
        throttlerLimitDetail: ThrottlerLimitDetail,
    ) -> Result<T, ThrottlerGuardError> {
        Err(
            ThrottlerException::new(Some(self.getErrorMessage(context, &throttlerLimitDetail)))
                .into(),
        )
    }

    pub fn getErrorMessage(
        &self,
        _context: &ExecutionContext,
        _throttlerLimitDetail: &ThrottlerLimitDetail,
    ) -> String {
        self.options
            .object_options()
            .and_then(|options| options.errorMessage.clone())
            .unwrap_or_else(|| self.errorMessage.clone())
    }
}
