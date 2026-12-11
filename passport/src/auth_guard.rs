use crate::interfaces::AuthModuleOptions;
use crate::options::defaultOptions;
use crate::passport::{AuthOutcome, PassportError, globalPassport};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub const NO_STRATEGY_ERROR: &str = "In order to use \"defaultStrategy\", please, ensure to import PassportModule in each place where AuthGuard() is being used. Otherwise, passport won't work correctly.";

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AuthStrategyType {
    One(String),
    Many(Vec<String>),
}

impl From<&str> for AuthStrategyType {
    fn from(value: &str) -> Self {
        Self::One(value.to_string())
    }
}

impl From<String> for AuthStrategyType {
    fn from(value: String) -> Self {
        Self::One(value)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AuthRequest {
    pub body: Value,
    pub authInfo: Option<Value>,
    pub properties: Map<String, Value>,
    pub loggedInUser: Option<Value>,
}

impl AuthRequest {
    pub fn new(body: Value) -> Self {
        Self {
            body,
            ..Self::default()
        }
    }

    pub fn logIn(&mut self, user: Value, _options: &AuthModuleOptions) {
        self.loggedInUser = Some(user);
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExecutionContext {
    pub request: AuthRequest,
    pub response: Value,
}

impl ExecutionContext {
    pub fn new(request: AuthRequest) -> Self {
        Self {
            request,
            response: Value::Null,
        }
    }

    pub fn switchToHttp(&mut self) -> &mut Self {
        self
    }

    pub fn getRequest(&mut self) -> &mut AuthRequest {
        &mut self.request
    }

    pub fn getResponse(&mut self) -> &mut Value {
        &mut self.response
    }
}

#[derive(Debug, thiserror::Error, Clone, PartialEq)]
pub enum UnauthorizedException {
    #[error("Unauthorized")]
    Unauthorized,
    #[error("{0}")]
    Passport(#[from] PassportError),
}

pub trait IAuthGuard {
    fn canActivate(
        &mut self,
        context: &mut ExecutionContext,
    ) -> Result<bool, UnauthorizedException>;
    fn logIn(&self, request: &mut AuthRequest) -> Result<(), UnauthorizedException>;
    fn handleRequest(
        &self,
        err: Option<PassportError>,
        user: Option<Value>,
        info: Option<Value>,
        context: &ExecutionContext,
        status: Option<Value>,
    ) -> Result<Value, UnauthorizedException>;
    fn getAuthenticateOptions(&self, context: &ExecutionContext) -> Option<AuthModuleOptions>;
    fn getRequest<'a>(&self, context: &'a mut ExecutionContext) -> &'a mut AuthRequest;
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AuthGuardTemplate {
    pub type_: Option<AuthStrategyType>,
    pub options: AuthModuleOptions,
}

pub fn AuthGuard(type_: Option<AuthStrategyType>) -> Arc<AuthGuardTemplate> {
    static AUTH_GUARDS: OnceLock<Mutex<HashMap<String, Arc<AuthGuardTemplate>>>> = OnceLock::new();
    let key = match &type_ {
        Some(AuthStrategyType::One(value)) => value.clone(),
        Some(AuthStrategyType::Many(values)) => values.join(","),
        None => "default".to_string(),
    };
    let mut cache = AUTH_GUARDS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .expect("auth guard memoize cache lock poisoned");
    if let Some(guard) = cache.get(&key) {
        return Arc::clone(guard);
    }
    let guard = Arc::new(createAuthGuard(type_));
    cache.insert(key, Arc::clone(&guard));
    guard
}

pub fn createAuthGuard(type_: Option<AuthStrategyType>) -> AuthGuardTemplate {
    AuthGuardTemplate {
        type_,
        options: AuthModuleOptions::default(),
    }
}

impl AuthGuardTemplate {
    pub fn new(type_: Option<AuthStrategyType>, options: Option<AuthModuleOptions>) -> Self {
        if type_.is_none()
            && options
                .as_ref()
                .and_then(|options| options.defaultStrategy.as_ref())
                .is_none()
        {
            eprintln!("{NO_STRATEGY_ERROR}");
        }
        Self {
            type_,
            options: options.unwrap_or_default(),
        }
    }

    fn resolve_strategy_type(&self) -> Result<Vec<String>, UnauthorizedException> {
        let type_ = self
            .type_
            .as_ref()
            .or(self.options.defaultStrategy.as_ref())
            .ok_or(UnauthorizedException::Unauthorized)?;
        Ok(match type_ {
            AuthStrategyType::One(value) => vec![value.clone()],
            AuthStrategyType::Many(values) => values.clone(),
        })
    }

    pub fn getResponse<'a>(&self, context: &'a mut ExecutionContext) -> &'a mut Value {
        context.switchToHttp().getResponse()
    }
}

impl IAuthGuard for AuthGuardTemplate {
    fn canActivate(
        &mut self,
        context: &mut ExecutionContext,
    ) -> Result<bool, UnauthorizedException> {
        let mut options = self.options.clone();
        if let Some(authenticate_options) = self.getAuthenticateOptions(context) {
            if authenticate_options.defaultStrategy.is_some() {
                options.defaultStrategy = authenticate_options.defaultStrategy;
            }
            if authenticate_options.session.is_some() {
                options.session = authenticate_options.session;
            }
            if authenticate_options.property.is_some() {
                options.property = authenticate_options.property;
            }
            options.extra.extend(authenticate_options.extra);
        }

        let property = options
            .property
            .clone()
            .unwrap_or_else(|| defaultOptions().property);
        let strategy_types = self.resolve_strategy_type()?;
        let request_body = context.request.body.clone();
        let passportFn = createPassportContext();
        let mut last_err = None;
        for strategy in strategy_types {
            match passportFn(&strategy, &request_body) {
                Ok((user, info, status)) => {
                    context.request.authInfo = info.clone();
                    let user = self.handleRequest(None, Some(user), info, context, status)?;
                    context.request.properties.insert(property, user);
                    return Ok(true);
                }
                Err(err) => last_err = Some(err),
            }
        }

        self.handleRequest(last_err, None, None, context, None)?;
        Ok(false)
    }

    fn logIn(&self, request: &mut AuthRequest) -> Result<(), UnauthorizedException> {
        let property = self
            .options
            .property
            .clone()
            .unwrap_or_else(|| defaultOptions().property);
        let user = request
            .properties
            .get(&property)
            .cloned()
            .ok_or(UnauthorizedException::Unauthorized)?;
        request.logIn(user, &self.options);
        Ok(())
    }

    fn handleRequest(
        &self,
        err: Option<PassportError>,
        user: Option<Value>,
        _info: Option<Value>,
        _context: &ExecutionContext,
        _status: Option<Value>,
    ) -> Result<Value, UnauthorizedException> {
        if let Some(err) = err {
            return Err(UnauthorizedException::Passport(err));
        }
        user.ok_or(UnauthorizedException::Unauthorized)
    }

    fn getAuthenticateOptions(&self, _context: &ExecutionContext) -> Option<AuthModuleOptions> {
        None
    }

    fn getRequest<'a>(&self, context: &'a mut ExecutionContext) -> &'a mut AuthRequest {
        context.switchToHttp().getRequest()
    }
}

pub fn createPassportContext()
-> impl Fn(&str, &Value) -> Result<AuthOutcome, PassportError> + Send + Sync {
    |type_, request| globalPassport().authenticate(type_, request)
}
