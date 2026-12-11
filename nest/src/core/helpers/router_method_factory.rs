//! Source: nestjs-upstream/packages/core/helpers/router-method-factory.ts.

use crate::common::enums::RequestMethod as CommonRequestMethod;

pub const REQUEST_METHOD_MAP: &[(CommonRequestMethod, &str)] = &[
    (CommonRequestMethod::Get, "get"),
    (CommonRequestMethod::Post, "post"),
    (CommonRequestMethod::Put, "put"),
    (CommonRequestMethod::Delete, "delete"),
    (CommonRequestMethod::Patch, "patch"),
    (CommonRequestMethod::All, "all"),
    (CommonRequestMethod::Options, "options"),
    (CommonRequestMethod::Head, "head"),
    (CommonRequestMethod::Search, "search"),
    (CommonRequestMethod::Propfind, "propfind"),
    (CommonRequestMethod::Proppatch, "proppatch"),
    (CommonRequestMethod::Mkcol, "mkcol"),
    (CommonRequestMethod::Copy, "copy"),
    (CommonRequestMethod::Move, "move"),
    (CommonRequestMethod::Lock, "lock"),
    (CommonRequestMethod::Unlock, "unlock"),
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouterMethodFactory;

impl RouterMethodFactory {
    pub fn method_name(request_method: CommonRequestMethod) -> &'static str {
        REQUEST_METHOD_MAP
            .iter()
            .find_map(|(method, name)| (*method == request_method).then_some(*name))
            .expect("all RequestMethod variants are mapped")
    }

    pub fn get(
        target: &impl HttpServerMethodRegistry,
        request_method: CommonRequestMethod,
    ) -> &'static str {
        let method_name = Self::method_name(request_method);
        if target.has_method(method_name) {
            method_name
        } else {
            "use"
        }
    }
}

pub trait HttpServerMethodRegistry {
    fn has_method(&self, method_name: &str) -> bool;
}
