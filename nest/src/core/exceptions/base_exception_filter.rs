//! Source: nestjs-upstream/packages/core/exceptions/base-exception-filter.ts.

use crate::common::enums::HttpStatus;
use crate::common::exceptions::HttpException;
use std::error::Error;
use std::fmt;

pub const UNKNOWN_EXCEPTION_MESSAGE: &str = "Internal server error";
pub const INVALID_MIDDLEWARE_CONFIGURATION: &str =
    "An invalid middleware configuration has been passed inside the module 'configure()' method.";
pub const UNHANDLED_RUNTIME_EXCEPTION: &str = "Unhandled Runtime Exception.";
pub const INVALID_EXCEPTION_FILTER: &str = "Invalid exception filters (@UseFilters()).";
pub const MICROSERVICES_PACKAGE_NOT_FOUND_EXCEPTION: &str =
    "Unable to load @nestjs/microservices package. (Please make sure that it's already installed.)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidClassModuleKind {
    Provider,
    Controller,
    Filter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyToken {
    Class(String),
    String(String),
    Symbol(String),
    Undefined,
    Object,
}

impl DependencyToken {
    pub fn class(name: impl Into<String>) -> Self {
        Self::Class(name.into())
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub fn symbol(value: impl Into<String>) -> Self {
        Self::Symbol(value.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InjectorDependencyContext {
    pub index: Option<usize>,
    pub name: Option<DependencyToken>,
    pub dependencies: Vec<DependencyToken>,
    pub key: Option<String>,
}

impl InjectorDependencyContext {
    pub fn for_constructor(index: usize, dependencies: Vec<DependencyToken>) -> Self {
        let name = dependencies.get(index).cloned();
        Self {
            index: Some(index),
            name,
            dependencies,
            key: None,
        }
    }

    pub fn for_property(key: impl Into<String>) -> Self {
        Self {
            index: None,
            name: None,
            dependencies: Vec::new(),
            key: Some(key.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleRefContext {
    pub id: String,
    pub name: Option<String>,
}

impl ModuleRefContext {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: Some(name.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceivedValue {
    Null,
    String(String),
    Other {
        formatted: String,
        type_name: String,
    },
}

impl ReceivedValue {
    pub fn other(formatted: impl Into<String>, type_name: impl Into<String>) -> Self {
        Self::Other {
            formatted: formatted.into(),
            type_name: type_name.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeExceptionKind {
    RuntimeException,
    CircularDependencyException,
    InvalidClassModuleException,
    InvalidClassScopeException,
    InvalidClassException,
    InvalidExceptionFilterException,
    InvalidMiddlewareConfigurationException,
    InvalidMiddlewareException,
    InvalidModuleException,
    UndefinedDependencyException,
    UndefinedForwardRefException,
    UndefinedModuleException,
    UnknownDependenciesException,
    UnknownElementException,
    UnknownExportException,
    UnknownModuleException,
    UnknownRequestMappingException,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeException {
    pub kind: RuntimeExceptionKind,
    pub message: String,
    pub module_ref: Option<String>,
    pub metadata_id: Option<String>,
}

impl RuntimeException {
    pub fn new(message: impl Into<String>) -> Self {
        Self::with_kind(RuntimeExceptionKind::RuntimeException, message)
    }

    pub fn with_kind(kind: RuntimeExceptionKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            module_ref: None,
            metadata_id: None,
        }
    }

    pub fn what(&self) -> &str {
        &self.message
    }

    pub fn circular_dependency(context: Option<&str>) -> Self {
        let ctx = context
            .map(|context| format!(" inside {context}"))
            .unwrap_or_default();
        Self::with_kind(
            RuntimeExceptionKind::CircularDependencyException,
            format!(
                "A circular dependency has been detected{ctx}. Please, make sure that each side of a bidirectional relationships are decorated with \"forwardRef()\". Note that circular relationships between custom providers (e.g., factories) are not supported since functions cannot be called more than once."
            ),
        )
    }

    pub fn invalid_class_module(
        metatype_used_as_a_module: impl Into<String>,
        scope: &[&str],
        class_kind: InvalidClassModuleKind,
    ) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::InvalidClassModuleException,
            using_invalid_class_as_a_module_message(
                &metatype_used_as_a_module.into(),
                scope,
                class_kind,
            ),
        )
    }

    pub fn invalid_class_scope(name: Option<&str>) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::InvalidClassScopeException,
            invalid_class_scope_message(name),
        )
    }

    pub fn invalid_class(value: impl fmt::Display) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::InvalidClassException,
            invalid_class_message(&value.to_string()),
        )
    }

    pub fn invalid_exception_filter() -> Self {
        Self::with_kind(
            RuntimeExceptionKind::InvalidExceptionFilterException,
            INVALID_EXCEPTION_FILTER,
        )
    }

    pub fn invalid_middleware_configuration() -> Self {
        Self::with_kind(
            RuntimeExceptionKind::InvalidMiddlewareConfigurationException,
            INVALID_MIDDLEWARE_CONFIGURATION,
        )
    }

    pub fn invalid_middleware(name: impl Into<String>) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::InvalidMiddlewareException,
            invalid_middleware_message(&name.into()),
        )
    }

    pub fn invalid_module(
        parent_module: Option<&str>,
        index: usize,
        scope: &[&str],
        received_value: ReceivedValue,
    ) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::InvalidModuleException,
            invalid_module_message(parent_module, index, scope, received_value),
        )
    }

    pub fn undefined_dependency(
        type_name: impl Into<String>,
        context: InjectorDependencyContext,
        module_ref: Option<&ModuleRefContext>,
    ) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::UndefinedDependencyException,
            unknown_dependencies_message(type_name.into(), &context, module_ref),
        )
    }

    pub fn undefined_forward_ref(scope: &[&str]) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::UndefinedForwardRefException,
            undefined_forwardref_message(scope),
        )
    }

    pub fn undefined_module(parent_module: Option<&str>, index: usize, scope: &[&str]) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::UndefinedModuleException,
            undefined_module_message(parent_module, index, scope),
        )
    }

    pub fn unknown_dependencies(
        type_name: impl Into<String>,
        context: InjectorDependencyContext,
        module_ref: Option<&ModuleRefContext>,
        metadata_id: Option<String>,
    ) -> Self {
        let module_id = module_ref.map(|module| module.id.clone());
        let mut exception = Self::with_kind(
            RuntimeExceptionKind::UnknownDependenciesException,
            unknown_dependencies_message(type_name.into(), &context, module_ref),
        );
        exception.module_ref = module_id;
        exception.metadata_id = metadata_id;
        exception
    }

    pub fn unknown_element(name: Option<&str>) -> Self {
        let name = name.unwrap_or("given");
        Self::with_kind(
            RuntimeExceptionKind::UnknownElementException,
            format!(
                "Nest could not find {name} element (this provider does not exist in the current context)"
            ),
        )
    }

    pub fn unknown_export(token: impl Into<String>, module_name: impl Into<String>) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::UnknownExportException,
            unknown_export_message(&token.into(), &module_name.into()),
        )
    }

    pub fn unknown_module(module_name: Option<&str>) -> Self {
        let module_fragment = module_name
            .map(|name| format!("\"{name}\""))
            .unwrap_or_else(|| "it".to_string());
        Self::with_kind(
            RuntimeExceptionKind::UnknownModuleException,
            format!(
                "Nest could not select the given module ({module_fragment} does not exist in current context)."
            ),
        )
    }

    pub fn unknown_request_mapping(metatype_name: Option<&str>) -> Self {
        Self::with_kind(
            RuntimeExceptionKind::UnknownRequestMappingException,
            unknown_request_mapping_message(metatype_name),
        )
    }
}

impl fmt::Display for RuntimeException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for RuntimeException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exception {
    pub message: String,
}

impl Exception {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<Exception> for RuntimeException {
    fn from(exception: Exception) -> Self {
        Self::new(exception.message)
    }
}

impl From<RuntimeException> for Exception {
    fn from(exception: RuntimeException) -> Self {
        Self::new(exception.message)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExceptionObject {
    Runtime(RuntimeException),
    Http(HttpException),
    HttpError { status_code: u16, message: String },
    Intrinsic(String),
    Unknown(String),
}

impl ExceptionObject {
    pub fn message(&self) -> &str {
        match self {
            Self::Runtime(exception) => exception.what(),
            Self::Http(exception) => &exception.message,
            Self::HttpError { message, .. } | Self::Intrinsic(message) | Self::Unknown(message) => {
                message
            }
        }
    }

    pub fn runtime_kind(&self) -> Option<RuntimeExceptionKind> {
        match self {
            Self::Runtime(exception) => Some(exception.kind),
            _ => None,
        }
    }

    pub fn is_intrinsic(&self) -> bool {
        matches!(self, Self::Intrinsic(_))
    }
}

impl From<RuntimeException> for ExceptionObject {
    fn from(exception: RuntimeException) -> Self {
        Self::Runtime(exception)
    }
}

impl From<HttpException> for ExceptionObject {
    fn from(exception: HttpException) -> Self {
        Self::Http(exception)
    }
}

impl From<Exception> for ExceptionObject {
    fn from(exception: Exception) -> Self {
        Self::Runtime(exception.into())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArgumentsHost {
    args: Vec<String>,
}

impl ArgumentsHost {
    pub fn new(args: Vec<String>) -> Self {
        Self { args }
    }

    pub fn get_arg_by_index(&self, index: usize) -> Option<&str> {
        self.args.get(index).map(String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExceptionResponseBody {
    Text(String),
    Object {
        status_code: u16,
        message: String,
        error: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionResponse {
    pub status_code: u16,
    pub body: ExceptionResponseBody,
    pub ended: bool,
    pub logged: bool,
}

impl ExceptionResponse {
    pub fn text(status_code: u16, body: impl Into<String>) -> Self {
        Self {
            status_code,
            body: ExceptionResponseBody::Text(body.into()),
            ended: false,
            logged: false,
        }
    }

    pub fn object(status_code: u16, message: impl Into<String>, error: Option<String>) -> Self {
        Self {
            status_code,
            body: ExceptionResponseBody::Object {
                status_code,
                message: message.into(),
                error,
            },
            ended: false,
            logged: false,
        }
    }

    pub fn message(&self) -> &str {
        match &self.body {
            ExceptionResponseBody::Text(message) => message,
            ExceptionResponseBody::Object { message, .. } => message,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaseExceptionFilter {
    pub headers_sent: bool,
}

impl BaseExceptionFilter {
    pub fn catch(&self, exception: &ExceptionObject, host: &ArgumentsHost) -> ExceptionResponse {
        match exception {
            ExceptionObject::Http(http_exception) => self.catch_http(http_exception),
            _ => self.handle_unknown_error(exception, host),
        }
    }

    pub fn handle_unknown_error(
        &self,
        exception: &ExceptionObject,
        _host: &ArgumentsHost,
    ) -> ExceptionResponse {
        let mut response = match exception {
            ExceptionObject::HttpError {
                status_code,
                message,
            } => ExceptionResponse::object(*status_code, message, None),
            _ => ExceptionResponse::object(
                HttpStatus::InternalServerError.as_u16(),
                UNKNOWN_EXCEPTION_MESSAGE,
                None,
            ),
        };
        response.ended = self.headers_sent;
        response.logged = !exception.is_intrinsic();
        response
    }

    pub fn is_exception_object(&self, exception: &ExceptionObject) -> bool {
        !exception.message().is_empty()
    }

    pub fn is_http_error(&self, exception: &ExceptionObject) -> bool {
        matches!(exception, ExceptionObject::HttpError { .. })
    }

    fn catch_http(&self, exception: &HttpException) -> ExceptionResponse {
        let body = exception.get_response();
        let mut response = ExceptionResponse::object(
            body.status_code,
            body.message,
            body.error.map(str::to_string),
        );
        response.ended = self.headers_sent;
        response
    }
}

pub fn invalid_middleware_message(name: &str) -> String {
    format!("The middleware doesn't provide the 'use' method ({name})")
}

pub fn invalid_class_message(value: &str) -> String {
    format!("ModuleRef cannot instantiate class ({value} is not constructable).")
}

pub fn invalid_class_scope_message(name: Option<&str>) -> String {
    format!(
        "{} is marked as a scoped provider. Request and transient-scoped providers can't be used in combination with \"get()\" method. Please, use \"resolve()\" instead.",
        name.filter(|name| !name.is_empty()).unwrap_or("This class")
    )
}

pub fn undefined_forwardref_message(scope: &[&str]) -> String {
    format!(
        "Nest cannot create the module instance. Often, this is because of a circular dependency between modules. Use forwardRef() to avoid it.\n\n(Read more: https://docs.nestjs.com/fundamentals/circular-dependency)\nScope [{}]\n",
        stringify_scope(scope)
    )
}

pub fn invalid_module_message(
    parent_module: Option<&str>,
    index: usize,
    scope: &[&str],
    received_value: ReceivedValue,
) -> String {
    let parent_module_name = parent_module.unwrap_or("module");
    let (formatted_value, received_type) = match received_value {
        ReceivedValue::Null => ("null".to_string(), "null".to_string()),
        ReceivedValue::String(value) => (format!("\"{value}\""), "string".to_string()),
        ReceivedValue::Other {
            formatted,
            type_name,
        } => (formatted, type_name),
    };

    format!(
        "Nest cannot create the {parent_module_name} instance.\nReceived an unexpected value at index [{index}] of the {parent_module_name} \"imports\" array.\nThe received value `{formatted_value}` is of type \"{received_type}\".\n\nScope [{}]",
        stringify_scope(scope)
    )
}

pub fn using_invalid_class_as_a_module_message(
    metatype_used_as_a_module: &str,
    scope: &[&str],
    class_kind: InvalidClassModuleKind,
) -> String {
    let metatype_name_quote = format!("\"{metatype_used_as_a_module}\"");
    let hint = match class_kind {
        InvalidClassModuleKind::Controller => format!(
            "{metatype_name_quote} is decorated with @Controller() and cannot appear in the \"imports\" array of a module. Please move {metatype_name_quote} to the \"controllers\" array of the importing module instead."
        ),
        InvalidClassModuleKind::Provider => format!(
            "{metatype_name_quote} is decorated with @Injectable() and cannot appear in the \"imports\" array of a module. Please move {metatype_name_quote} to the \"providers\" array of the importing module instead."
        ),
        InvalidClassModuleKind::Filter => format!(
            "{metatype_name_quote} is decorated with @Catch() and cannot appear in the \"imports\" array of a module. Please move {metatype_name_quote} to the \"providers\" array (using the APP_FILTER token to apply it globally) or apply it via @UseFilters() instead."
        ),
    };

    format!("{hint}\n\nScope [{}]\n", stringify_scope(scope))
}

pub fn undefined_module_message(
    parent_module: Option<&str>,
    index: usize,
    scope: &[&str],
) -> String {
    let parent_module_name = parent_module.unwrap_or("module");
    format!(
        "Nest cannot create the {parent_module_name} instance.\nThe module at index [{index}] of the {parent_module_name} \"imports\" array is undefined.\n\nPotential causes:\n- A circular dependency between modules. Use forwardRef() to avoid it. Read more: https://docs.nestjs.com/fundamentals/circular-dependency\n- The module at index [{index}] is of type \"undefined\". Check your import statements and the type of the module.\n\nScope [{}]",
        stringify_scope(scope)
    )
}

pub fn unknown_export_message(token: &str, module_name: &str) -> String {
    format!(
        "Nest cannot export a provider/module that is not a part of the currently processed module ({module_name}). Please verify whether the exported {token} is available in this particular context.\n\nPossible Solutions:\n- Is {token} part of the relevant providers/imports within {module_name}?\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors\n"
    )
}

pub fn unknown_request_mapping_message(metatype_name: Option<&str>) -> String {
    match metatype_name.filter(|name| !name.is_empty()) {
        Some(class_name) => format!(
            "An invalid controller has been detected. \"{class_name}\" does not have the @Controller() decorator but it is being listed in the \"controllers\" array of some module."
        ),
        None => "An invalid controller has been detected. Perhaps, one of your controllers is missing the @Controller() decorator.".to_string(),
    }
}

pub fn unknown_dependencies_message(
    type_name: String,
    unknown_dependency_context: &InjectorDependencyContext,
    module_ref: Option<&ModuleRefContext>,
) -> String {
    let index = unknown_dependency_context.index;
    let module_name = module_ref
        .and_then(|module| module.name.as_deref())
        .unwrap_or("current");
    let unknown_dependency_name =
        dependency_name(unknown_dependency_context.name.as_ref(), "dependency", true);
    let is_import_type_issue = index
        .and_then(|index| unknown_dependency_context.dependencies.get(index))
        .is_some_and(|dependency| {
            matches!(
                dependency,
                DependencyToken::Undefined | DependencyToken::Object
            )
        });
    let potential_solutions = if is_import_type_issue {
        import_type_potential_solutions(index.unwrap_or_default())
    } else if module_name != "current" {
        named_module_potential_solutions(module_name, &unknown_dependency_name)
    } else {
        current_module_potential_solutions(&unknown_dependency_name)
    };

    let mut message = format!("Nest can't resolve dependencies of the {type_name}");
    let Some(index) = index else {
        let key = unknown_dependency_context
            .key
            .as_deref()
            .unwrap_or("unknown");
        message.push_str(&format!(
            ". Please make sure that the \"{key}\" property is available in the current context.{potential_solutions}"
        ));
        return message;
    };

    let mut dependency_names = unknown_dependency_context
        .dependencies
        .iter()
        .map(|dependency| dependency_name(Some(dependency), "+", false))
        .collect::<Vec<_>>();
    if dependency_names.len() <= index {
        dependency_names.resize(index + 1, "+".to_string());
    }
    dependency_names[index] = "?".to_string();

    let token_fragment = if !is_import_type_issue && unknown_dependency_context.name.is_some() {
        format!(" {unknown_dependency_name}")
    } else {
        String::new()
    };
    let context_label = if is_import_type_issue {
        "current"
    } else {
        module_name
    };

    message.push_str(" (");
    message.push_str(&dependency_names.join(", "));
    message.push_str(&format!(
        "). Please make sure that the argument{token_fragment} at index [{index}] is available in the {context_label} module."
    ));
    message.push_str(&potential_solutions);
    message
}

fn dependency_name(
    dependency: Option<&DependencyToken>,
    fallback_value: &str,
    disambiguated: bool,
) -> String {
    match dependency {
        Some(DependencyToken::Class(name)) => name.clone(),
        Some(DependencyToken::Symbol(name)) => name.clone(),
        Some(DependencyToken::String(value)) if disambiguated => format!("\"{value}\""),
        Some(DependencyToken::String(value)) => value.clone(),
        Some(DependencyToken::Object) => "Object".to_string(),
        Some(DependencyToken::Undefined) | None => fallback_value.to_string(),
    }
}

fn stringify_scope(scope: &[&str]) -> String {
    scope.join(" -> ")
}

fn import_type_potential_solutions(index: usize) -> String {
    format!(
        "\n\nPotential solutions:\n- The dependency at index [{index}] appears to be undefined at runtime\n- This commonly occurs when using 'import type' instead of 'import' for injectable classes\n- Check your imports and change:\n  x import type {{ SomeService }} from './some.service';\n  v import {{ SomeService }} from './some.service';\n- Ensure the imported class is decorated with @Injectable() or is a valid provider\n- If using dynamic imports, ensure the class is available at runtime, not just for type checking\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors"
    )
}

fn named_module_potential_solutions(module_name: &str, dependency_name: &str) -> String {
    format!(
        "\n\nPotential solutions:\n- Is {module_name} a valid NestJS module?\n- If {dependency_name} is a provider, is it part of the current {module_name}?\n- If {dependency_name} is exported from a separate @Module, is that module imported within {module_name}?\n  @Module({{\n    imports: [ /* the Module containing {dependency_name} */ ]\n  }})\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors"
    )
}

fn current_module_potential_solutions(dependency_name: &str) -> String {
    format!(
        "\n\nPotential solutions:\n- If {dependency_name} is a provider, is it part of the current Module?\n- If {dependency_name} is exported from a separate @Module, is that module imported within Module?\n  @Module({{\n    imports: [ /* the Module containing {dependency_name} */ ]\n  }})\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors"
    )
}
