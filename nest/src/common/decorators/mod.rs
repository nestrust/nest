//! Decorator metadata markers for upstream `packages/common/decorators`.
//!
//! Rust value builders for upstream decorator metadata from paths such as
//! `packages/common/decorators/core/controller.decorator.ts`,
//! `packages/common/decorators/core/injectable.decorator.ts`, and
//! `packages/common/decorators/http/request-mapping.decorator.ts`.

pub mod core;
pub mod http;
pub mod modules;

pub use core::{
    Bind, BoundParamDecorator, CommonDecorator, Controller, DecoratorCapabilities, DecoratorItem,
    DecoratorMetadata, DecoratorTarget, Dependencies, DependencyInput, EnhancerDecoratorKind,
    Injectable, MetadataValue, SetMetadata, UseEnhancers, apply_decorators, catch, inject,
    optional, use_filters, use_guards, use_interceptors, use_pipes,
};
pub use http::{
    CreateParamDecorator, ParamData, Route, RouteParamDecorator, RouteParamDecoratorMetadata,
    assign_custom_parameter_metadata, assign_metadata, body, headers, host_param, ip, next, param,
    query, raw_body, req, request, res, response, route_param_metadata_key, session, uploaded_file,
    uploaded_files,
};
pub use modules::Module;

#[cfg(test)]
mod tests {
    use super::{
        Bind, CommonDecorator, Controller, DecoratorItem, DecoratorMetadata, DecoratorTarget,
        Dependencies, DependencyInput, Injectable, MetadataValue, Module, Route, SetMetadata,
        UseEnhancers, apply_decorators, assign_metadata, body, host_param, ip, next, param,
        raw_body, req, request, res, response, session, uploaded_file, uploaded_files,
    };
    use crate::common::constants::{
        GUARDS_METADATA, INTERCEPTORS_METADATA, PARAMTYPES_METADATA, PIPES_METADATA,
        RESPONSE_PASSTHROUGH_METADATA,
    };
    use crate::common::decorators::{CreateParamDecorator, ParamData, query};
    use crate::common::enums::RouteParamtypes;
    use crate::common::interfaces::Scope;
    use crate::core::metadata::{HandlerId, InjectionToken, ModuleId, ProviderScope};

    struct CatsController;
    struct CatsService;
    struct ConfigService;
    struct AuthGuard;
    struct LoggingInterceptor;
    struct ParseIntPipe;

    #[test]
    fn controller_and_injectable_build_core_metadata() {
        let controller = Controller::new("cats")
            .with_host(":account.example.com")
            .with_version("1")
            .metadata_for(InjectionToken::of::<CatsController>());
        let provider = Injectable::new()
            .with_scope(Scope::Request)
            .metadata_for(InjectionToken::of::<CatsService>());

        assert_eq!(controller.base_path, "cats");
        assert_eq!(controller.host.as_deref(), Some(":account.example.com"));
        assert_eq!(controller.version.as_deref(), Some("1"));
        assert_eq!(provider.scope, ProviderScope::Request);
    }

    #[test]
    fn module_builder_collects_metadata_arrays() {
        let service = InjectionToken::of::<CatsService>();
        let provider = Injectable::new().metadata_for(service.clone());
        let controller =
            Controller::new("cats").metadata_for(InjectionToken::of::<CatsController>());

        let module = Module::new()
            .with_import(ModuleId::named("ConfigModule"))
            .with_provider(provider)
            .with_controller(controller)
            .with_export(service.clone())
            .global()
            .metadata_for(ModuleId::named("CatsModule"));

        assert!(module.global);
        assert_eq!(module.imports[0].as_str(), "ConfigModule");
        assert_eq!(module.exports, vec![service]);
    }

    #[test]
    fn route_builder_carries_http_metadata() {
        let route = Route::get("cats")
            .with_status(200)
            .with_header("cache-control", "no-store")
            .with_redirect("/cats", Some(302))
            .with_render("cats/index")
            .with_sse()
            .with_version("1")
            .metadata_for(HandlerId::named("CatsController::find_all"));

        assert_eq!(route.path, "cats");
        assert_eq!(route.status, Some(200));
        assert_eq!(route.headers[0].name, "cache-control");
        assert_eq!(route.redirect.unwrap().status_code, Some(302));
        assert_eq!(route.render.as_deref(), Some("cats/index"));
        assert!(route.sse);
        assert_eq!(route.version.as_deref(), Some("1"));

        assert_eq!(
            Route::options("/").method,
            crate::common::enums::RequestMethod::Options
        );
        assert_eq!(
            Route::head("/").method,
            crate::common::enums::RequestMethod::Head
        );
        assert_eq!(
            Route::all("/").method,
            crate::common::enums::RequestMethod::All
        );
        assert_eq!(
            Route::search("/").method,
            crate::common::enums::RequestMethod::Search
        );
        assert_eq!(
            Route::propfind("/").method,
            crate::common::enums::RequestMethod::Propfind
        );
        assert_eq!(
            Route::proppatch("/").method,
            crate::common::enums::RequestMethod::Proppatch
        );
        assert_eq!(
            Route::mkcol("/").method,
            crate::common::enums::RequestMethod::Mkcol
        );
        assert_eq!(
            Route::copy("/").method,
            crate::common::enums::RequestMethod::Copy
        );
        assert_eq!(
            Route::move_("/").method,
            crate::common::enums::RequestMethod::Move
        );
        assert_eq!(
            Route::lock("/").method,
            crate::common::enums::RequestMethod::Lock
        );
        assert_eq!(
            Route::unlock("/").method,
            crate::common::enums::RequestMethod::Unlock
        );
    }

    #[test]
    fn dependency_helpers_match_inject_and_optional() {
        let required = super::inject(InjectionToken::of::<CatsService>());
        let optional = super::optional(InjectionToken::of::<ConfigService>());

        assert!(!required.optional);
        assert!(optional.optional);
    }

    #[test]
    fn set_metadata_writes_class_and_method_metadata_with_key_trace() {
        let roles = SetMetadata::new("roles", MetadataValue::TextList(vec!["admin".to_owned()]));
        let mut class_metadata = DecoratorMetadata::new();
        let mut method_metadata = DecoratorMetadata::new();

        roles
            .apply(
                &DecoratorTarget::class::<CatsController>(),
                &mut class_metadata,
            )
            .unwrap();
        roles
            .apply(
                &DecoratorTarget::method::<CatsController>("find_all"),
                &mut method_metadata,
            )
            .unwrap();

        assert_eq!(roles.key(), "roles");
        assert_eq!(
            class_metadata.custom("roles"),
            Some(&MetadataValue::TextList(vec!["admin".to_owned()]))
        );
        assert_eq!(
            method_metadata.custom("roles"),
            class_metadata.custom("roles")
        );
    }

    #[test]
    fn dependencies_flattens_inputs_and_sets_paramtypes_metadata() {
        let target = DecoratorTarget::class::<CatsController>();
        let mut metadata = DecoratorMetadata::new();
        let service = InjectionToken::of::<CatsService>();
        let config = InjectionToken::of::<ConfigService>();

        let dependencies = Dependencies::from_nested([
            DependencyInput::Nested(vec![DependencyInput::from(service.clone())]),
            DependencyInput::from(config.clone()),
        ]);

        dependencies.apply(&target, &mut metadata).unwrap();

        assert_eq!(
            dependencies.dependencies(),
            &[service.clone(), config.clone()]
        );
        assert_eq!(
            metadata.custom(PARAMTYPES_METADATA),
            Some(&MetadataValue::Tokens(vec![service, config]))
        );
    }

    #[test]
    fn apply_decorators_runs_decorators_in_order() {
        let target = DecoratorTarget::class::<CatsController>();
        let mut metadata = DecoratorMetadata::new();
        let guards = UseEnhancers::guards([DecoratorItem::guard::<AuthGuard>()]);
        let roles = SetMetadata::new("roles", "admin");

        apply_decorators(&target, &mut metadata, &[&guards, &roles]).unwrap();

        assert_eq!(
            metadata.enhancer_items(GUARDS_METADATA),
            &[DecoratorItem::guard::<AuthGuard>()]
        );
        assert_eq!(
            metadata.custom("roles"),
            Some(&MetadataValue::from("admin"))
        );
    }

    #[test]
    fn use_enhancers_extend_arrays_and_validate_items() {
        let target = DecoratorTarget::method::<CatsController>("find_all");
        let mut metadata = DecoratorMetadata::new();
        let guards = UseEnhancers::guards([
            DecoratorItem::guard::<AuthGuard>(),
            DecoratorItem::guard::<AuthGuard>(),
        ]);
        let more_guards = UseEnhancers::guards([DecoratorItem::guard::<AuthGuard>()]);
        let interceptors =
            UseEnhancers::interceptors([DecoratorItem::interceptor::<LoggingInterceptor>()]);

        apply_decorators(
            &target,
            &mut metadata,
            &[&guards, &more_guards, &interceptors],
        )
        .unwrap();

        assert_eq!(metadata.enhancer_items(GUARDS_METADATA).len(), 3);
        assert_eq!(
            metadata.enhancer_items(INTERCEPTORS_METADATA),
            &[DecoratorItem::interceptor::<LoggingInterceptor>()]
        );
        assert!(
            UseEnhancers::pipes([DecoratorItem::function::<CatsService>()])
                .apply(&target, &mut metadata)
                .is_err()
        );
    }

    #[test]
    fn use_pipes_and_filters_match_upstream_metadata_keys() {
        struct HttpFilter;

        let target = DecoratorTarget::class::<CatsController>();
        let mut metadata = DecoratorMetadata::new();

        UseEnhancers::pipes([DecoratorItem::pipe::<ParseIntPipe>()])
            .apply(&target, &mut metadata)
            .unwrap();
        UseEnhancers::filters([DecoratorItem::filter::<HttpFilter>()])
            .apply(&target, &mut metadata)
            .unwrap();

        assert_eq!(
            metadata.enhancer_items(PIPES_METADATA),
            &[DecoratorItem::pipe::<ParseIntPipe>()]
        );
        assert_eq!(
            metadata.enhancer_items(crate::common::constants::EXCEPTION_FILTERS_METADATA),
            &[DecoratorItem::filter::<HttpFilter>()]
        );
    }

    #[test]
    fn bind_applies_parameter_decorators_to_method_indexes() {
        let target = DecoratorTarget::method::<CatsController>("find_all");
        let mut metadata = DecoratorMetadata::new();

        Bind::new([
            req(),
            param(Some("id")).with_pipe(InjectionToken::of::<ParseIntPipe>()),
        ])
        .apply(&target, &mut metadata)
        .unwrap();

        assert_eq!(metadata.bound_param_decorators().len(), 2);
        assert_eq!(
            metadata.route_args()["0:0"].paramtype,
            Some(RouteParamtypes::Request)
        );
        assert_eq!(
            metadata.route_args()["5:1"].data,
            Some(ParamData::Text("id".to_owned()))
        );
        assert_eq!(metadata.route_args()["5:1"].pipes.len(), 1);
    }

    #[test]
    fn route_param_helpers_assign_metadata_and_response_passthrough() {
        let mut metadata = DecoratorMetadata::new();
        body(Some("name")).bind(&mut metadata, 0);
        query(None::<&str>).bind(&mut metadata, 1);
        res(true).bind(&mut metadata, 2);

        assert_eq!(
            metadata.route_args()["3:0"].data,
            Some(ParamData::Text("name".to_owned()))
        );
        assert_eq!(
            metadata.route_args()["4:1"].paramtype,
            Some(RouteParamtypes::Query)
        );
        assert!(metadata.response_passthrough());
        assert_eq!(
            metadata
                .custom(RESPONSE_PASSTHROUGH_METADATA)
                .map(|_| "unexpected"),
            None
        );
    }

    #[test]
    fn route_param_aliases_cover_upstream_http_param_decorators() {
        let mut metadata = DecoratorMetadata::new();

        request().bind(&mut metadata, 0);
        response(false).bind(&mut metadata, 1);
        next().bind(&mut metadata, 2);
        ip().bind(&mut metadata, 3);
        session().bind(&mut metadata, 4);
        uploaded_file(Some("avatar")).bind(&mut metadata, 5);
        uploaded_files().bind(&mut metadata, 6);
        raw_body().bind(&mut metadata, 7);
        host_param(Some("account")).bind(&mut metadata, 8);

        assert_eq!(
            metadata.route_args()["0:0"].paramtype,
            Some(RouteParamtypes::Request)
        );
        assert_eq!(
            metadata.route_args()["1:1"].paramtype,
            Some(RouteParamtypes::Response)
        );
        assert_eq!(
            metadata.route_args()["2:2"].paramtype,
            Some(RouteParamtypes::Next)
        );
        assert_eq!(
            metadata.route_args()["11:3"].paramtype,
            Some(RouteParamtypes::Ip)
        );
        assert_eq!(
            metadata.route_args()["7:4"].paramtype,
            Some(RouteParamtypes::Session)
        );
        assert_eq!(
            metadata.route_args()["8:5"].data,
            Some(ParamData::Text("avatar".to_owned()))
        );
        assert_eq!(
            metadata.route_args()["9:6"].paramtype,
            Some(RouteParamtypes::Files)
        );
        assert_eq!(
            metadata.route_args()["12:7"].paramtype,
            Some(RouteParamtypes::RawBody)
        );
        assert_eq!(
            metadata.route_args()["10:8"].data,
            Some(ParamData::Text("account".to_owned()))
        );
    }

    #[test]
    fn assign_metadata_preserves_upstream_route_arg_key_format() {
        let mut args = std::collections::BTreeMap::new();

        assign_metadata(
            &mut args,
            RouteParamtypes::Param,
            0,
            Some(ParamData::Text("id".to_owned())),
            vec![InjectionToken::of::<ParseIntPipe>()],
        );

        assert!(args.contains_key("5:0"));
        assert_eq!(args["5:0"].index, 0);
    }

    #[test]
    fn create_param_decorator_stores_custom_factory_and_runs_enhancers() {
        let mut metadata = DecoratorMetadata::new();

        CreateParamDecorator::new("userFactory")
            .with_enhancer(param(Some("id")))
            .bind(
                &mut metadata,
                0,
                Some(ParamData::Text("user".to_owned())),
                vec![InjectionToken::of::<ParseIntPipe>()],
            );

        assert_eq!(
            metadata.route_args()["userFactory:0"]
                .custom_factory
                .as_deref(),
            Some("userFactory")
        );
        assert_eq!(
            metadata.route_args()["5:0"].data,
            Some(ParamData::Text("id".to_owned()))
        );
    }
}
