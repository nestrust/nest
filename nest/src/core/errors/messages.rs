//! Source: nestjs-upstream/packages/core/errors/messages.ts.

use crate::core::metadata::{InjectionToken, ModuleId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InjectorDependencyContext {
    pub index: Option<usize>,
    pub name: Option<InjectionToken>,
    pub dependencies: Vec<Option<InjectionToken>>,
    pub key: Option<String>,
}

impl InjectorDependencyContext {
    pub fn at_index(index: usize) -> Self {
        Self {
            index: Some(index),
            name: None,
            dependencies: Vec::new(),
            key: None,
        }
    }

    pub fn with_name(mut self, name: InjectionToken) -> Self {
        self.name = Some(name);
        self
    }

    pub fn with_dependencies(mut self, dependencies: Vec<Option<InjectionToken>>) -> Self {
        self.dependencies = dependencies;
        self
    }

    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
}

pub fn unknown_dependencies_message(
    provider_type: impl AsRef<str>,
    context: &InjectorDependencyContext,
    module_ref: Option<&ModuleId>,
) -> String {
    let module_name = module_ref.map(ModuleId::as_str).unwrap_or("current");
    let dependency_name_label = dependency_name(context.name.as_ref(), "dependency", true);
    let is_import_type_issue = context.index.is_some_and(|index| {
        context
            .dependencies
            .get(index)
            .is_some_and(|dependency| dependency.is_none())
    });

    let potential_solutions = if module_name != "current" {
        format!(
            "\n\nPotential solutions:\n- Is {module_name} a valid NestJS module?\n- If {dependency_name_label} is a provider, is it part of the current {module_name}?\n- If {dependency_name_label} is exported from a separate @Module, is that module imported within {module_name}?\n  @Module({{\n    imports: [ /* the Module containing {dependency_name_label} */ ]\n  }})\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors"
        )
    } else if is_import_type_issue {
        format!(
            "\n\nPotential solutions:\n- The dependency at index [{}] appears to be undefined at runtime\n- This commonly occurs when using 'import type' instead of 'import' for injectable classes\n- Check your imports and change:\n  import type {{ SomeService }} from './some.service';\n  import {{ SomeService }} from './some.service';\n- Ensure the imported class is decorated with @Injectable() or is a valid provider\n- If using dynamic imports, ensure the class is available at runtime, not just for type checking\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors",
            context.index.unwrap()
        )
    } else {
        format!(
            "\n\nPotential solutions:\n- If {dependency_name_label} is a provider, is it part of the current Module?\n- If {dependency_name_label} is exported from a separate @Module, is that module imported within Module?\n  @Module({{\n    imports: [ /* the Module containing {dependency_name_label} */ ]\n  }})\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors"
        )
    };

    let mut message = format!(
        "Nest can't resolve dependencies of the {}",
        provider_type.as_ref()
    );

    let Some(index) = context.index else {
        let key = context.key.as_deref().unwrap_or("unknown");
        message.push_str(&format!(
            ". Please make sure that the \"{key}\" property is available in the current context.{potential_solutions}"
        ));
        return message;
    };

    let mut dependencies = context
        .dependencies
        .iter()
        .map(|dependency| dependency_name(dependency.as_ref(), "+", false))
        .collect::<Vec<_>>();
    if index >= dependencies.len() {
        dependencies.resize(index + 1, "+".to_owned());
    }
    dependencies[index] = "?".to_owned();

    let token_fragment = if !is_import_type_issue && context.name.is_some() {
        format!(" {dependency_name_label}")
    } else {
        String::new()
    };
    let context_label = if is_import_type_issue {
        "current"
    } else {
        module_name
    };

    message.push_str(" (");
    message.push_str(&dependencies.join(", "));
    message.push_str("). Please make sure that the argument");
    message.push_str(&token_fragment);
    message.push_str(&format!(
        " at index [{index}] is available in the {context_label} module."
    ));
    message.push_str(&potential_solutions);
    message
}

pub fn invalid_middleware_message(name: &str) -> String {
    format!("The middleware doesn't provide the 'use' method ({name})")
}

pub fn undefined_forwardref_message(scope: &[impl AsRef<str>]) -> String {
    format!(
        "Nest cannot create the module instance. Often, this is because of a circular dependency between modules. Use forwardRef() to avoid it.\n\n(Read more: https://docs.nestjs.com/fundamentals/circular-dependency)\nScope [{}]\n",
        stringify_scope(scope)
    )
}

pub fn undefined_module_message(
    parent_module: Option<&str>,
    index: usize,
    scope: &[impl AsRef<str>],
) -> String {
    let parent_module_name = parent_module.unwrap_or("module");
    format!(
        "Nest cannot create the {parent_module_name} instance.\nThe module at index [{index}] of the {parent_module_name} \"imports\" array is undefined.\n\nPotential causes:\n- A circular dependency between modules. Use forwardRef() to avoid it. Read more: https://docs.nestjs.com/fundamentals/circular-dependency\n- The module at index [{index}] is of type \"undefined\". Check your import statements and the type of the module.\n\nScope [{}]",
        stringify_scope(scope)
    )
}

pub fn unknown_export_message(token: Option<&InjectionToken>, module: impl AsRef<str>) -> String {
    let token = token.map(InjectionToken::label).unwrap_or("item");
    let module = module.as_ref();
    format!(
        "Nest cannot export a provider/module that is not a part of the currently processed module ({module}). Please verify whether the exported {token} is available in this particular context.\n\nPossible Solutions:\n- Is {token} part of the relevant providers/imports within {module}?\n\nFor more common dependency resolution issues, see: https://docs.nestjs.com/faq/common-errors\n"
    )
}

pub fn invalid_class_message(value: impl AsRef<str>) -> String {
    format!(
        "ModuleRef cannot instantiate class ({} is not constructable).",
        value.as_ref()
    )
}

pub fn invalid_class_scope_message(name: Option<&str>) -> String {
    format!(
        "{} is marked as a scoped provider. Request and transient-scoped providers can't be used in combination with \"get()\" method. Please, use \"resolve()\" instead.",
        name.unwrap_or("This class")
    )
}

pub fn unknown_request_mapping(class_name: Option<&str>) -> String {
    match class_name {
        Some(class_name) if !class_name.is_empty() => format!("An invalid controller has been detected. \"{class_name}\" does not have the @Controller() decorator but it is being listed in the \"controllers\" array of some module."),
        _ => "An invalid controller has been detected. Perhaps, one of your controllers is missing the @Controller() decorator.".to_owned(),
    }
}

pub const INVALID_MIDDLEWARE_CONFIGURATION: &str =
    "An invalid middleware configuration has been passed inside the module 'configure()' method.";
pub const UNHANDLED_RUNTIME_EXCEPTION: &str = "Unhandled Runtime Exception.";
pub const INVALID_EXCEPTION_FILTER: &str = "Invalid exception filters (@UseFilters()).";
pub const MICROSERVICES_PACKAGE_NOT_FOUND_EXCEPTION: &str =
    "Unable to load @nestjs/microservices package. (Please make sure that it's already installed.)";

fn dependency_name(
    dependency: Option<&InjectionToken>,
    fallback_value: &str,
    disambiguated: bool,
) -> String {
    dependency.map_or_else(
        || fallback_value.to_owned(),
        |dependency| {
            let label = dependency.label();
            if disambiguated {
                format!("\"{label}\"")
            } else {
                label.to_owned()
            }
        },
    )
}

fn stringify_scope(scope: &[impl AsRef<str>]) -> String {
    scope
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<_>>()
        .join(" -> ")
}
