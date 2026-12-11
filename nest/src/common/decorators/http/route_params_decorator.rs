use crate::common::decorators::core::apply_decorators::DecoratorMetadata;
use crate::common::enums::RouteParamtypes;
use crate::common::interfaces::ParamType;
use crate::core::metadata::InjectionToken;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamData {
    Text(String),
    Number(i64),
}

impl From<&str> for ParamData {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for ParamData {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<i64> for ParamData {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteParamDecoratorMetadata {
    pub index: usize,
    pub paramtype: Option<RouteParamtypes>,
    pub data: Option<ParamData>,
    pub pipes: Vec<InjectionToken>,
    pub custom_factory: Option<String>,
}

impl RouteParamDecoratorMetadata {
    pub fn key(&self) -> String {
        match &self.custom_factory {
            Some(factory) => format!("{factory}:{}", self.index),
            None => {
                route_param_metadata_key(self.paramtype.expect("standard route param"), self.index)
            }
        }
    }

    pub fn param_type(&self) -> Option<ParamType> {
        self.paramtype.map(ParamType::from)
    }
}

pub fn route_param_metadata_key(paramtype: RouteParamtypes, index: usize) -> String {
    format!("{}:{index}", paramtype.as_u8())
}

pub fn assign_metadata(
    args: &mut BTreeMap<String, RouteParamDecoratorMetadata>,
    paramtype: RouteParamtypes,
    index: usize,
    data: Option<ParamData>,
    pipes: Vec<InjectionToken>,
) {
    let metadata = RouteParamDecoratorMetadata {
        index,
        paramtype: Some(paramtype),
        data,
        pipes,
        custom_factory: None,
    };
    args.insert(metadata.key(), metadata);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteParamDecorator {
    pub(crate) paramtype: RouteParamtypes,
    pub(crate) data: Option<ParamData>,
    pub(crate) pipes: Vec<InjectionToken>,
    response_passthrough: bool,
}

impl RouteParamDecorator {
    pub fn new(paramtype: RouteParamtypes) -> Self {
        Self {
            paramtype,
            data: None,
            pipes: Vec::new(),
            response_passthrough: false,
        }
    }

    pub fn with_data(mut self, data: impl Into<ParamData>) -> Self {
        self.data = Some(data.into());
        self
    }

    pub fn with_pipe(mut self, pipe: InjectionToken) -> Self {
        self.pipes.push(pipe);
        self
    }

    pub fn passthrough(mut self) -> Self {
        self.response_passthrough = true;
        self
    }

    pub fn bind(&self, metadata: &mut DecoratorMetadata, index: usize) {
        if self.paramtype == RouteParamtypes::Response && self.response_passthrough {
            metadata.response_passthrough = true;
        }
        assign_metadata(
            &mut metadata.route_args,
            self.paramtype,
            index,
            self.data.clone(),
            self.pipes.clone(),
        );
    }
}

pub fn req() -> RouteParamDecorator {
    RouteParamDecorator::new(RouteParamtypes::Request)
}

pub fn request() -> RouteParamDecorator {
    req()
}

pub fn res(passthrough: bool) -> RouteParamDecorator {
    let decorator = RouteParamDecorator::new(RouteParamtypes::Response);
    if passthrough {
        decorator.passthrough()
    } else {
        decorator
    }
}

pub fn response(passthrough: bool) -> RouteParamDecorator {
    res(passthrough)
}

pub fn next() -> RouteParamDecorator {
    RouteParamDecorator::new(RouteParamtypes::Next)
}

pub fn ip() -> RouteParamDecorator {
    RouteParamDecorator::new(RouteParamtypes::Ip)
}

pub fn session() -> RouteParamDecorator {
    RouteParamDecorator::new(RouteParamtypes::Session)
}

pub fn body(data: Option<impl Into<ParamData>>) -> RouteParamDecorator {
    let decorator = RouteParamDecorator::new(RouteParamtypes::Body);
    data.map_or(decorator.clone(), |data| decorator.with_data(data))
}

pub fn query(data: Option<impl Into<ParamData>>) -> RouteParamDecorator {
    let decorator = RouteParamDecorator::new(RouteParamtypes::Query);
    data.map_or(decorator.clone(), |data| decorator.with_data(data))
}

pub fn param(data: Option<impl Into<ParamData>>) -> RouteParamDecorator {
    let decorator = RouteParamDecorator::new(RouteParamtypes::Param);
    data.map_or(decorator.clone(), |data| decorator.with_data(data))
}

pub fn headers(data: Option<impl Into<ParamData>>) -> RouteParamDecorator {
    let decorator = RouteParamDecorator::new(RouteParamtypes::Headers);
    data.map_or(decorator.clone(), |data| decorator.with_data(data))
}

pub fn host_param(data: Option<impl Into<ParamData>>) -> RouteParamDecorator {
    let decorator = RouteParamDecorator::new(RouteParamtypes::Host);
    data.map_or(decorator.clone(), |data| decorator.with_data(data))
}

pub fn uploaded_file(file_key: Option<impl Into<ParamData>>) -> RouteParamDecorator {
    let decorator = RouteParamDecorator::new(RouteParamtypes::File);
    file_key.map_or(decorator.clone(), |file_key| decorator.with_data(file_key))
}

pub fn uploaded_files() -> RouteParamDecorator {
    RouteParamDecorator::new(RouteParamtypes::Files)
}

pub fn raw_body() -> RouteParamDecorator {
    RouteParamDecorator::new(RouteParamtypes::RawBody)
}
