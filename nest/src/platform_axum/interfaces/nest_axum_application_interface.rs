//! Port path for upstream `packages/platform-express/interfaces/nest-express-application.interface.ts`.

use crate::platform_axum::adapters::CorsConfig;
use crate::platform_axum::adapters::utils::get_body_parser_options;

use super::{
    AxumBodyParserRegistration, NestAxumBodyParserOptions, NestAxumBodyParserType,
    ServeStaticOptions,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestAxumApplicationOptions {
    pub settings: Vec<AxumSetting>,
    pub engines: Vec<AxumEngineRegistration>,
    pub enabled: Vec<String>,
    pub disabled: Vec<String>,
    pub static_assets: Vec<AxumStaticAssetsRegistration>,
    pub cors: Option<CorsConfig>,
    pub body_parsers: Vec<AxumBodyParserRegistration>,
    pub base_views_dirs: Vec<String>,
    pub view_engine: Option<String>,
    pub locals: Vec<AxumLocal>,
}

impl NestAxumApplicationOptions {
    pub fn set(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.settings.push(AxumSetting::new(key, value));
        self
    }

    pub fn engine(mut self, extension: impl Into<String>, engine: impl Into<String>) -> Self {
        self.engines
            .push(AxumEngineRegistration::new(extension, engine));
        self
    }

    pub fn enable(mut self, setting: impl Into<String>) -> Self {
        self.enabled.push(setting.into());
        self
    }

    pub fn disable(mut self, setting: impl Into<String>) -> Self {
        self.disabled.push(setting.into());
        self
    }

    pub fn use_static_assets(
        mut self,
        path: impl Into<String>,
        options: ServeStaticOptions,
    ) -> Self {
        self.static_assets
            .push(AxumStaticAssetsRegistration::new(path, options));
        self
    }

    pub fn use_static_assets_options(mut self, options: ServeStaticOptions) -> Self {
        self.static_assets
            .push(AxumStaticAssetsRegistration::from_options(options));
        self
    }

    pub fn enable_cors(mut self, options: CorsConfig) -> Self {
        self.cors = Some(options);
        self
    }

    pub fn use_body_parser(
        mut self,
        parser: NestAxumBodyParserType,
        raw_body: bool,
        options: Option<NestAxumBodyParserOptions>,
    ) -> Self {
        self.body_parsers.push(AxumBodyParserRegistration {
            parser,
            options: get_body_parser_options(raw_body, options),
        });
        self
    }

    pub fn set_base_views_dir(mut self, path: impl Into<BaseViewsDir>) -> Self {
        self.base_views_dirs = path.into().0;
        self
    }

    pub fn set_view_engine(mut self, engine: impl Into<String>) -> Self {
        self.view_engine = Some(engine.into());
        self
    }

    pub fn set_local(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.locals.push(AxumLocal::new(key, value));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumSetting {
    pub key: String,
    pub value: String,
}

impl AxumSetting {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumEngineRegistration {
    pub extension: String,
    pub engine: String,
}

impl AxumEngineRegistration {
    pub fn new(extension: impl Into<String>, engine: impl Into<String>) -> Self {
        Self {
            extension: extension.into(),
            engine: engine.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumLocal {
    pub key: String,
    pub value: String,
}

impl AxumLocal {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxumStaticAssetsRegistration {
    pub path: Option<String>,
    pub options: ServeStaticOptions,
}

impl AxumStaticAssetsRegistration {
    pub fn new(path: impl Into<String>, options: ServeStaticOptions) -> Self {
        Self {
            path: Some(path.into()),
            options,
        }
    }

    pub fn from_options(options: ServeStaticOptions) -> Self {
        Self {
            path: None,
            options,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaseViewsDir(pub Vec<String>);

impl From<String> for BaseViewsDir {
    fn from(value: String) -> Self {
        Self(vec![value])
    }
}

impl From<&str> for BaseViewsDir {
    fn from(value: &str) -> Self {
        Self(vec![value.to_owned()])
    }
}

impl From<Vec<String>> for BaseViewsDir {
    fn from(value: Vec<String>) -> Self {
        Self(value)
    }
}
