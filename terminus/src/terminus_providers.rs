use crate::health_check::error_logger::{
    ERROR_LOGGER, ErrorLogger, JsonErrorLogger, PrettyErrorLogger,
};
use crate::health_check::logger::NOOP_LOGGER;
use crate::terminus_constants::{TERMINUS_LOGGER, TERMINUS_MODULE_OPTIONS};
use crate::terminus_options_interface::{TerminusLogger, TerminusModuleOptions};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderKind {
    Value,
    Factory,
    Class,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provider {
    pub provide: &'static str,
    pub kind: ProviderKind,
}

pub fn createOptionsProvider(_options: TerminusModuleOptions) -> Provider {
    Provider {
        provide: TERMINUS_MODULE_OPTIONS,
        kind: ProviderKind::Value,
    }
}

pub fn createAsyncOptionsProvider() -> Provider {
    Provider {
        provide: TERMINUS_MODULE_OPTIONS,
        kind: ProviderKind::Factory,
    }
}

pub fn createTerminusProviders(options: Option<TerminusModuleOptions>) -> Vec<Provider> {
    vec![
        Provider {
            provide: ERROR_LOGGER,
            kind: ProviderKind::Factory,
        },
        createLoggerProvider(options),
    ]
}

pub fn create_error_logger(options: &TerminusModuleOptions) -> Box<dyn ErrorLogger> {
    match options.errorLogStyle {
        Some("pretty") => Box::new(PrettyErrorLogger),
        _ => Box::new(JsonErrorLogger),
    }
}

pub fn createLoggerProvider(options: Option<TerminusModuleOptions>) -> Provider {
    let kind = match options.as_ref().map(|o| &o.logger) {
        Some(TerminusLogger::Disabled) => {
            let _ = NOOP_LOGGER;
            ProviderKind::Value
        }
        Some(TerminusLogger::Custom(_)) => ProviderKind::Value,
        _ => ProviderKind::Class,
    };

    Provider {
        provide: TERMINUS_LOGGER,
        kind,
    }
}
