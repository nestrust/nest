use nest::common::enums::HttpStatus;
use nest::common::interfaces::{
    CorsOptions, CorsOrigin, StaticOrigin, VersionValue, VersioningOptions,
};
use nest::core::adapters::HttpAdapter;
use nest::core::{HandlerId, RequestMethod as CoreRequestMethod, RouteMetadata};
use nest::platform_actix::{
    ActixAdapter, ActixRequestState, ActixStaticOptions, NestActixBodyParserOptions,
};
use nest::platform_axum::{
    AxumAdapter, AxumAdapterConfig, AxumParserMiddlewareState, BodyParserConfig, BodyParserKind,
    BodyParserLimit, BodyParserVerify, CorsConfig, MulterAsyncOptionsProvider, MulterException,
    MulterField, MulterInterceptorPlan, MulterModuleAsyncOptions, MulterModuleDefinition,
    MulterOptions, MulterUploadMode, MultipartConfig, MultipartFormMetadata,
    NestAxumApplicationOptions, NestAxumBodyParserOptions, NestAxumBodyParserType, RawBodyRequest,
    StaticFilesConfig, TowerLayerDecision, UploadedFileMetadata, VersionMatcherDecision,
    VersioningConfig, VersioningStrategy, get_body_parser_options, raw_body_parser,
    transform_multer_error, transform_multer_exception,
};
use nest::platform_axum::{
    BUSBOY_MULTIPART_BOUNDARY_NOT_FOUND, BUSBOY_MULTIPART_UNEXPECTED_END_OF_FORM,
    MULTER_LIMIT_FIELD_KEY, MULTER_LIMIT_FILE_SIZE, MULTER_LIMIT_UNEXPECTED_FILE,
    MULTER_MODULE_OPTIONS,
};
use serde_json::json;

fn default_multer_options() -> MulterOptions {
    MulterOptions::default()
}

fn file(field_name: &str) -> UploadedFileMetadata {
    UploadedFileMetadata::memory(field_name, format!("{field_name}.txt"), "text/plain", 1)
}

fn route(path: &str) -> RouteMetadata {
    RouteMetadata::new(
        HandlerId::named("CatsController::find_all"),
        CoreRequestMethod::Get,
        path,
    )
}

#[test]
fn upstream_platform_axum_get_body_parser_options_raw_body_false_returns_empty_options() {
    // Upstream: packages/platform-express/test/adapters/utils/get-body-parser-options.util.spec.ts
    // describe("when rawBody is false") it("should return empty options when no options provided")
    let result = get_body_parser_options(false, None);

    assert_eq!(result, NestAxumBodyParserOptions::default());
    assert_eq!(result.verify, None);
}

#[test]
fn upstream_platform_axum_get_body_parser_options_raw_body_false_preserves_provided_options() {
    // Upstream: packages/platform-express/test/adapters/utils/get-body-parser-options.util.spec.ts
    // it("should return provided options unchanged")
    let options = NestAxumBodyParserOptions {
        inflate: Some(true),
        limit: Some(BodyParserLimit::Text("10mb".to_owned())),
        extra: vec![("strict".to_owned(), "true".to_owned())],
        ..NestAxumBodyParserOptions::default()
    };

    let result = get_body_parser_options(false, Some(options.clone()));

    assert_eq!(result, options);
    assert_eq!(result.verify, None);
}

#[test]
fn upstream_platform_axum_get_body_parser_options_raw_body_true_includes_verify() {
    // Upstream: packages/platform-express/test/adapters/utils/get-body-parser-options.util.spec.ts
    // describe("when rawBody is true") it("should include verify function in options")
    let result = get_body_parser_options(true, None);

    assert_eq!(result.verify, Some(BodyParserVerify::RawBodyParser));
}

#[test]
fn upstream_platform_axum_get_body_parser_options_raw_body_true_merges_verify_with_options() {
    // Upstream: packages/platform-express/test/adapters/utils/get-body-parser-options.util.spec.ts
    // it("should merge verify with existing options")
    let result = get_body_parser_options(
        true,
        Some(NestAxumBodyParserOptions {
            limit: Some(BodyParserLimit::Text("10mb".to_owned())),
            ..NestAxumBodyParserOptions::default()
        }),
    );

    assert_eq!(result.limit, Some(BodyParserLimit::Text("10mb".to_owned())));
    assert_eq!(result.verify, Some(BodyParserVerify::RawBodyParser));
}

#[test]
fn upstream_platform_axum_raw_body_parser_assigns_buffer_and_always_returns_true() {
    // Upstream: packages/platform-express/test/adapters/utils/get-body-parser-options.util.spec.ts
    // describe("verify function (rawBodyParser)")
    let mut request = RawBodyRequest::default();
    let buffer = b"test data";

    assert!(raw_body_parser(&mut request, Some(buffer)));
    assert_eq!(request.raw_body, Some(buffer.to_vec()));

    let mut request = RawBodyRequest::default();
    assert!(raw_body_parser(&mut request, None));
    assert_eq!(request.raw_body, None);
}

#[test]
fn upstream_platform_axum_register_parser_middleware_skips_existing_json_parser() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // registerParserMiddleware() should not apply a parser middleware twice.
    let mut state = AxumParserMiddlewareState::default().with_applied("jsonParser");

    state.register_parser_middleware(true);

    assert_eq!(state.registered.len(), 1);
    assert_eq!(state.registered[0].middleware_name, "urlencodedParser");
    assert_eq!(
        state.registered[0].parser,
        NestAxumBodyParserType::Urlencoded
    );
    assert_eq!(
        state.registered[0].options.verify,
        Some(BodyParserVerify::RawBodyParser)
    );
    assert_eq!(
        state.registered[0].options.extra,
        vec![("extended".to_owned(), "true".to_owned())]
    );
}

#[test]
fn upstream_platform_axum_register_parser_middleware_registers_json_and_urlencoded_parsers() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // registerParserMiddleware() should register built-in json and urlencoded parsers.
    let mut state = AxumParserMiddlewareState::default();

    state.register_parser_middleware(false);

    assert_eq!(state.registered.len(), 2);
    assert_eq!(state.registered[0].middleware_name, "jsonParser");
    assert_eq!(state.registered[0].parser, NestAxumBodyParserType::Json);
    assert_eq!(
        state.registered[0].options,
        NestAxumBodyParserOptions::default()
    );
    assert_eq!(state.registered[1].middleware_name, "urlencodedParser");
    assert_eq!(
        state.registered[1].parser,
        NestAxumBodyParserType::Urlencoded
    );
    assert_eq!(
        state.registered[1].options.extra,
        vec![("extended".to_owned(), "true".to_owned())]
    );
    assert_eq!(state.registered[1].options.verify, None);
}

#[test]
fn upstream_platform_axum_register_parser_middleware_skips_both_custom_default_parsers() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // registerParserMiddleware() should not register default parsers when both are already applied.
    let mut state = AxumParserMiddlewareState::default()
        .with_applied("jsonParser")
        .with_applied("urlencodedParser");

    state.register_parser_middleware(false);

    assert!(state.registered.is_empty());
}

#[test]
fn upstream_platform_axum_application_use_body_parser_preserves_raw_body_verify_options() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // useBodyParser() forwards rawBody into getBodyParserOptions().
    let app = NestAxumApplicationOptions::default().use_body_parser(
        NestAxumBodyParserType::Text,
        true,
        Some(NestAxumBodyParserOptions {
            limit: Some(BodyParserLimit::Text("2mb".to_owned())),
            ..NestAxumBodyParserOptions::default()
        }),
    );

    assert_eq!(app.body_parsers.len(), 1);
    assert_eq!(app.body_parsers[0].parser, NestAxumBodyParserType::Text);
    assert_eq!(
        app.body_parsers[0].options.limit,
        Some(BodyParserLimit::Text("2mb".to_owned()))
    );
    assert_eq!(
        app.body_parsers[0].options.verify,
        Some(BodyParserVerify::RawBodyParser)
    );
}

#[test]
fn upstream_platform_axum_body_parser_content_type_matching_follows_enabled_parsers() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // Body parser selection is based on media type, ignoring charset parameters.
    let config = BodyParserConfig {
        raw: true,
        text: false,
        ..BodyParserConfig::default()
    };

    assert_eq!(
        config.parser_for_content_type("application/json; charset=utf-8"),
        Some(BodyParserKind::Json)
    );
    assert_eq!(
        config.parser_for_content_type("application/x-www-form-urlencoded"),
        Some(BodyParserKind::Form)
    );
    assert_eq!(
        config.parser_for_content_type("application/octet-stream"),
        Some(BodyParserKind::Raw)
    );
    assert_eq!(config.parser_for_content_type("text/plain"), None);
}

#[test]
fn upstream_platform_axum_adapter_plan_records_cors_static_and_multipart_layers() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // initHttpServer/registerParserMiddleware/useStaticAssets/enableCors decisions.
    let mut adapter = AxumAdapter::new(AxumAdapterConfig {
        body: BodyParserConfig {
            limit_bytes: 4096,
            ..BodyParserConfig::default()
        },
        cors: CorsConfig::permissive(),
        static_files: vec![StaticFilesConfig::new("public", "dist/public")],
        upload: nest::platform_axum::UploadConfig {
            multipart: MultipartConfig::memory(),
        },
        ..AxumAdapterConfig::default()
    });

    adapter.register_route(&route("/cats")).unwrap();
    let plan = adapter.application_plan();

    assert_eq!(plan.routes[0].path, "/cats");
    assert_eq!(
        plan.tower_layers[0],
        TowerLayerDecision::RequestBodyLimit { limit_bytes: 4096 }
    );
    assert!(matches!(plan.tower_layers[1], TowerLayerDecision::Cors(_)));
    assert_eq!(
        plan.tower_layers[2],
        TowerLayerDecision::Multipart {
            max_file_size_bytes: nest::platform_axum::DEFAULT_UPLOAD_FILE_LIMIT_BYTES,
            max_files: 20,
        }
    );
    assert_eq!(plan.static_mounts[0].mount_path, "/public");
    assert_eq!(plan.static_mounts[0].root_dir, "dist/public");
}

#[test]
fn upstream_platform_axum_uri_versioning_adds_default_version_prefix_to_routes() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // applyVersionFilter() with URI versioning prefixes the route path.
    let mut adapter = AxumAdapter::new(AxumAdapterConfig {
        versioning: VersioningConfig {
            strategy: VersioningStrategy::Uri,
            default_version: Some("1".to_owned()),
            ..VersioningConfig::default()
        },
        ..AxumAdapterConfig::default()
    });

    adapter.register_route(&route("cats")).unwrap();

    assert_eq!(adapter.routes()[0].path, "/v1/cats");
    assert_eq!(
        adapter.routes()[0].version_matcher,
        VersionMatcherDecision::UriSegment {
            segment: "v1".to_owned()
        }
    );
}

#[test]
fn upstream_platform_axum_header_and_media_type_versioning_keep_route_path_and_match_headers() {
    // Upstream: packages/platform-express/test/adapters/express-adapter.spec.ts
    // Non-URI versioning keeps the route path and stores matcher metadata.
    let mut header_route = route("/cats");
    header_route.version = Some("2".to_owned());
    let mut header_adapter = AxumAdapter::new(AxumAdapterConfig {
        versioning: VersioningConfig {
            strategy: VersioningStrategy::Header,
            header_name: "X-API-Version".to_owned(),
            ..VersioningConfig::default()
        },
        ..AxumAdapterConfig::default()
    });

    header_adapter.register_route(&header_route).unwrap();

    assert_eq!(header_adapter.routes()[0].path, "/cats");
    assert_eq!(
        header_adapter.routes()[0].version_matcher,
        VersionMatcherDecision::Header {
            name: "X-API-Version".to_owned(),
            value: "2".to_owned(),
        }
    );

    let mut media_route = route("/dogs");
    media_route.version = Some("3".to_owned());
    let mut media_adapter = AxumAdapter::new(AxumAdapterConfig {
        versioning: VersioningConfig {
            strategy: VersioningStrategy::MediaType,
            media_type_key: "version=".to_owned(),
            ..VersioningConfig::default()
        },
        ..AxumAdapterConfig::default()
    });

    media_adapter.register_route(&media_route).unwrap();

    assert_eq!(media_adapter.routes()[0].path, "/dogs");
    assert_eq!(
        media_adapter.routes()[0].version_matcher,
        VersionMatcherDecision::MediaType {
            key: "version=".to_owned(),
            value: "3".to_owned(),
        }
    );
}

#[test]
fn upstream_platform_fastify_register_parser_middleware_is_idempotent_and_records_raw_body() {
    // Upstream: packages/platform-fastify/test/adapters/fastify-adapter.spec.ts
    // registerParserMiddleware() registers the default parsers once.
    let mut adapter = ActixAdapter::default();

    adapter.register_parser_middleware(Some("api"), true);
    adapter.register_parser_middleware(Some("api"), true);

    let parsers = &adapter.instance().content_type_parsers;
    assert_eq!(parsers.len(), 2);
    assert_eq!(parsers[0].content_type, "application/x-www-form-urlencoded");
    assert!(parsers[0].raw_body);
    assert_eq!(parsers[0].parser.as_deref(), Some("fast-querystring.parse"));
    assert_eq!(parsers[1].content_type, "application/json");
    assert!(parsers[1].raw_body);
    assert_eq!(parsers[1].parser.as_deref(), Some("defaultJsonParser"));
    assert!(adapter.is_parser_registered());
}

#[test]
fn upstream_platform_fastify_use_body_parser_removes_content_type_from_options() {
    // Upstream: packages/platform-fastify/test/adapters/fastify-adapter.spec.ts
    // useBodyParser() deletes options.contentType before forwarding parser options.
    let mut adapter = ActixAdapter::default();

    adapter.use_body_parser(
        "application/vnd.api+json",
        false,
        Some(NestActixBodyParserOptions {
            content_type: Some("ignored".to_owned()),
            body_limit: Some(128),
            ..NestActixBodyParserOptions::default()
        }),
        Some("customParser"),
    );

    let parser = &adapter.instance().content_type_parsers[0];
    assert_eq!(parser.content_type, "application/vnd.api+json");
    assert!(!parser.raw_body);
    assert_eq!(parser.options.content_type, None);
    assert_eq!(parser.options.body_limit, Some(128));
    assert_eq!(parser.parser.as_deref(), Some("customParser"));
}

#[test]
fn upstream_platform_fastify_cors_static_assets_and_app_plan_are_recorded_for_actix() {
    // Upstream: packages/platform-fastify/test/adapters/fastify-adapter.spec.ts
    // enableCors()/useStaticAssets() register platform plugins and options.
    let mut adapter = ActixAdapter::default();

    adapter.enable_cors(Some(CorsOptions {
        origin: Some(CorsOrigin::Static(StaticOrigin::String(
            "https://example.com".to_owned(),
        ))),
        methods: Some(vec!["GET".to_owned(), "POST".to_owned()]),
        allowed_headers: Some(vec!["x-api-key".to_owned()]),
        exposed_headers: Some(vec!["x-total-count".to_owned()]),
        credentials: Some(true),
        max_age: Some(60),
        ..CorsOptions::default()
    }));
    adapter.use_static_assets(ActixStaticOptions {
        prefix: Some("/assets".to_owned()),
        ..ActixStaticOptions::new("public")
    });

    let plugins: Vec<_> = adapter
        .instance()
        .plugins
        .iter()
        .map(|plugin| plugin.plugin.as_str())
        .collect();
    assert_eq!(plugins, vec!["actix-cors", "actix-files"]);

    let plan = &adapter.instance().app_plan;
    let cors = plan.cors.as_ref().unwrap();
    assert_eq!(cors.origins, vec!["https://example.com"]);
    assert_eq!(cors.allowed_methods.len(), 2);
    assert_eq!(cors.allowed_headers[0].as_str(), "x-api-key");
    assert_eq!(cors.exposed_headers[0].as_str(), "x-total-count");
    assert!(cors.supports_credentials);
    assert_eq!(cors.max_age, Some(60));
    assert_eq!(plan.static_assets[0].mount_path, "/assets");
    assert_eq!(
        plan.static_assets[0].roots[0],
        std::path::PathBuf::from("public")
    );
}

#[test]
fn upstream_platform_fastify_version_constraint_derives_header_media_and_custom_versions() {
    // Upstream: packages/platform-fastify/test/adapters/fastify-adapter.spec.ts
    // Version constraint storage derives values from request headers.
    let header = VersioningOptions::Header {
        header: "x-api-version".to_owned(),
        default_version: None,
    };
    let header_constraint =
        nest::platform_actix::ActixVersionConstraint::<String>::new(Some(header));
    let header_request = ActixRequestState::default().with_header("X-API-Version", "7");

    assert_eq!(
        header_constraint.derive_constraint(&header_request),
        Some(VersionValue::from("7"))
    );

    let media = VersioningOptions::MediaType {
        key: "v=".to_owned(),
        default_version: None,
    };
    let media_constraint = nest::platform_actix::ActixVersionConstraint::<String>::new(Some(media));
    let media_request = ActixRequestState::default().with_header("Accept", "application/json;v=9");

    assert_eq!(
        media_constraint.derive_constraint(&media_request),
        Some(VersionValue::from("9"))
    );

    let custom = VersioningOptions::Custom {
        extractor: "x-custom-version".to_owned(),
        default_version: None,
    };
    let custom_constraint =
        nest::platform_actix::ActixVersionConstraint::<String>::new(Some(custom));
    let custom_request = ActixRequestState::default().with_header("x-custom-version", json!("11"));

    assert_eq!(
        custom_constraint.derive_constraint(&custom_request),
        Some(VersionValue::from("11"))
    );
}

#[test]
fn upstream_platform_axum_multer_module_register_provides_options_and_exports_token() {
    // Upstream: packages/platform-express/test/multer/multer/multer.module.spec.ts
    // MulterModule.register() should provide module options and export the options token.
    let options = MulterOptions {
        preserve_path: Some(true),
        ..MulterOptions::default()
    };

    let module = MulterModuleDefinition::register(options.clone());

    assert_eq!(module.module, "MulterModule");
    assert_eq!(module.options_provider, MULTER_MODULE_OPTIONS);
    assert_eq!(module.options, options);
    assert_eq!(module.exports, vec![MULTER_MODULE_OPTIONS]);
    assert!(module.module_id.starts_with("multer-module-"));
}

#[test]
fn upstream_platform_axum_multer_module_register_async_use_factory_provides_options() {
    // Upstream: packages/platform-express/test/multer/multer/multer.module.spec.ts
    // registerAsync({ useFactory }) should provide options with an empty default inject list.
    let module = nest::platform_axum::MulterAsyncModuleDefinition::register_async(
        MulterModuleAsyncOptions {
            use_factory: Some("createOptions".to_owned()),
            ..MulterModuleAsyncOptions::default()
        },
    );

    assert_eq!(module.module, "MulterModule");
    assert!(module.imports.is_empty());
    assert_eq!(module.exports, vec![MULTER_MODULE_OPTIONS]);
    assert_eq!(
        module.options_provider,
        MulterAsyncOptionsProvider::Factory {
            factory: "createOptions".to_owned(),
            inject: vec![],
        }
    );
    assert_eq!(module.class_provider, None);
}

#[test]
fn upstream_platform_axum_multer_module_register_async_use_existing_has_no_class_provider() {
    // Upstream: packages/platform-express/test/multer/multer/multer.module.spec.ts
    // registerAsync({ useExisting }) should use the existing options factory type.
    let module = nest::platform_axum::MulterAsyncModuleDefinition::register_async(
        MulterModuleAsyncOptions {
            use_existing: Some("ExistingOptionsFactory".to_owned()),
            ..MulterModuleAsyncOptions::default()
        },
    );

    assert_eq!(
        module.options_provider,
        MulterAsyncOptionsProvider::OptionsFactory {
            factory_type: "ExistingOptionsFactory".to_owned(),
        }
    );
    assert_eq!(module.class_provider, None);
    assert_eq!(module.exports, vec![MULTER_MODULE_OPTIONS]);
}

#[test]
fn upstream_platform_axum_multer_module_register_async_use_class_adds_class_provider() {
    // Upstream: packages/platform-express/test/multer/multer/multer.module.spec.ts
    // registerAsync({ useClass }) should add a provider for the class factory.
    let module = nest::platform_axum::MulterAsyncModuleDefinition::register_async(
        MulterModuleAsyncOptions {
            use_class: Some("ClassOptionsFactory".to_owned()),
            ..MulterModuleAsyncOptions::default()
        },
    );

    assert_eq!(
        module.options_provider,
        MulterAsyncOptionsProvider::OptionsFactory {
            factory_type: "ClassOptionsFactory".to_owned(),
        }
    );
    assert_eq!(
        module.class_provider,
        Some("ClassOptionsFactory".to_owned())
    );
    assert_eq!(module.exports, vec![MULTER_MODULE_OPTIONS]);
}

#[test]
fn upstream_platform_axum_transform_exception_behaves_as_identity_for_none_and_http_exception() {
    // Upstream: packages/platform-express/test/multer/multer/multer.utils.spec.ts
    // transformException() should preserve undefined and existing HttpException values.
    assert_eq!(transform_multer_exception(None), None);

    let existing =
        nest::common::exceptions::HttpException::new(HttpStatus::InternalServerError, "response");
    assert_eq!(
        transform_multer_exception(Some(MulterException::Http(existing.clone()))),
        Some(MulterException::Http(existing))
    );
}

#[test]
fn upstream_platform_axum_transform_exception_maps_multer_and_busboy_errors() {
    // Upstream: packages/platform-express/test/multer/multer/multer.utils.spec.ts
    // transformException() maps Multer/busboy messages to Nest HTTP exceptions.
    let file_size = transform_multer_error(nest::platform_axum::MulterError::new(
        MULTER_LIMIT_FILE_SIZE,
    ));
    assert_eq!(file_size.status, HttpStatus::PayloadTooLarge);

    let field_key = transform_multer_error(nest::platform_axum::MulterError::new(
        MULTER_LIMIT_FIELD_KEY,
    ));
    assert_eq!(field_key.status, HttpStatus::BadRequest);

    let boundary = transform_multer_error(nest::platform_axum::MulterError::new(
        BUSBOY_MULTIPART_BOUNDARY_NOT_FOUND,
    ));
    assert_eq!(boundary.status, HttpStatus::BadRequest);
    assert_eq!(boundary.message, BUSBOY_MULTIPART_BOUNDARY_NOT_FOUND);

    let end_of_form = transform_multer_error(nest::platform_axum::MulterError::new(
        BUSBOY_MULTIPART_UNEXPECTED_END_OF_FORM,
    ));
    assert_eq!(end_of_form.status, HttpStatus::BadRequest);
    assert_eq!(
        end_of_form.message,
        format!("Multipart: {BUSBOY_MULTIPART_UNEXPECTED_END_OF_FORM}")
    );
}

#[test]
fn upstream_platform_axum_transform_exception_appends_field_to_unexpected_file_message() {
    // Upstream: packages/platform-express/test/multer/multer/multer.utils.spec.ts
    // transformException() appends the field property to the error message.
    let error = transform_multer_error(
        nest::platform_axum::MulterError::new(MULTER_LIMIT_UNEXPECTED_FILE).with_field("foo"),
    );

    assert_eq!(error.status, HttpStatus::BadRequest);
    assert_eq!(error.message, "Unexpected field - foo");
}

#[test]
fn upstream_platform_axum_file_interceptor_returns_metatype_with_intercept_shape() {
    // Upstream: packages/platform-express/test/multer/interceptors/file.interceptor.spec.ts
    // it("should return metatype with expected structure")
    let plan = MulterInterceptorPlan::file_interceptor(
        "file",
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.upstream_name, "FileInterceptor");
    assert_eq!(
        plan.mode,
        MulterUploadMode::Single {
            field_name: "file".to_owned()
        }
    );
}

#[test]
fn upstream_platform_axum_file_interceptor_calls_single_with_expected_params() {
    // Upstream: packages/platform-express/test/multer/interceptors/file.interceptor.spec.ts
    // it("should call single() with expected params")
    let field_name = "file";
    let plan = MulterInterceptorPlan::file_interceptor(
        field_name,
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(
        plan.mode,
        MulterUploadMode::Single {
            field_name: field_name.to_owned()
        }
    );
    assert_eq!(
        plan.validate_form(&MultipartFormMetadata {
            files: vec![file(field_name)],
            ..MultipartFormMetadata::default()
        }),
        Ok(())
    );
}

#[test]
fn upstream_platform_axum_file_interceptor_transforms_exception() {
    // Upstream: packages/platform-express/test/multer/interceptors/file.interceptor.spec.ts
    // it("should transform exception")
    let plan = MulterInterceptorPlan::file_interceptor(
        "file",
        &default_multer_options(),
        &default_multer_options(),
    );
    let error = plan
        .validate_form(&MultipartFormMetadata {
            files: vec![file("unexpected")],
            ..MultipartFormMetadata::default()
        })
        .unwrap_err();

    assert_eq!(error.status, HttpStatus::BadRequest);
    assert_eq!(error.message, "Unexpected field - unexpected");
}

#[test]
fn upstream_platform_axum_files_interceptor_returns_metatype_with_intercept_shape() {
    // Upstream: packages/platform-express/test/multer/interceptors/files.interceptor.spec.ts
    // it("should return metatype with expected structure")
    let plan = MulterInterceptorPlan::files_interceptor(
        "file",
        None,
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.upstream_name, "FilesInterceptor");
    assert_eq!(
        plan.mode,
        MulterUploadMode::Array {
            field_name: "file".to_owned(),
            max_count: None
        }
    );
}

#[test]
fn upstream_platform_axum_files_interceptor_calls_array_with_expected_params() {
    // Upstream: packages/platform-express/test/multer/interceptors/files.interceptor.spec.ts
    // it("should call array() with expected params")
    let field_name = "file";
    let max_count = 10;
    let plan = MulterInterceptorPlan::files_interceptor(
        field_name,
        Some(max_count),
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(
        plan.mode,
        MulterUploadMode::Array {
            field_name: field_name.to_owned(),
            max_count: Some(max_count)
        }
    );
    assert_eq!(
        plan.validate_form(&MultipartFormMetadata {
            files: vec![file(field_name); max_count],
            ..MultipartFormMetadata::default()
        }),
        Ok(())
    );
}

#[test]
fn upstream_platform_axum_files_interceptor_transforms_exception() {
    // Upstream: packages/platform-express/test/multer/interceptors/files.interceptor.spec.ts
    // it("should transform exception")
    let plan = MulterInterceptorPlan::files_interceptor(
        "file",
        Some(1),
        &default_multer_options(),
        &default_multer_options(),
    );
    let error = plan
        .validate_form(&MultipartFormMetadata {
            files: vec![file("file"), file("file")],
            ..MultipartFormMetadata::default()
        })
        .unwrap_err();

    assert_eq!(error.status, HttpStatus::BadRequest);
    assert_eq!(error.message, "Unexpected field - file");
}

#[test]
fn upstream_platform_axum_file_fields_interceptor_returns_metatype_with_intercept_shape() {
    // Upstream: packages/platform-express/test/multer/interceptors/file-fields.interceptor.spec.ts
    // it("should return metatype with expected structure")
    let fields = vec![
        MulterField::new("file", Some(1)),
        MulterField::new("anotherFile", Some(1)),
    ];
    let plan = MulterInterceptorPlan::file_fields_interceptor(
        fields.clone(),
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.upstream_name, "FileFieldsInterceptor");
    assert_eq!(plan.mode, MulterUploadMode::Fields(fields));
}

#[test]
fn upstream_platform_axum_file_fields_interceptor_calls_fields_with_expected_params() {
    // Upstream: packages/platform-express/test/multer/interceptors/file-fields.interceptor.spec.ts
    // it("should call object with expected params")
    let fields = vec![
        MulterField::new("file", Some(1)),
        MulterField::new("anotherFile", Some(2)),
    ];
    let plan = MulterInterceptorPlan::file_fields_interceptor(
        fields.clone(),
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.mode, MulterUploadMode::Fields(fields));
    assert_eq!(
        plan.validate_form(&MultipartFormMetadata {
            files: vec![file("file"), file("anotherFile"), file("anotherFile")],
            ..MultipartFormMetadata::default()
        }),
        Ok(())
    );
}

#[test]
fn upstream_platform_axum_file_fields_interceptor_transforms_exception() {
    // Upstream: packages/platform-express/test/multer/interceptors/file-fields.interceptor.spec.ts
    // it("should transform exception")
    let plan = MulterInterceptorPlan::file_fields_interceptor(
        vec![MulterField::new("file", Some(1))],
        &default_multer_options(),
        &default_multer_options(),
    );
    let error = plan
        .validate_form(&MultipartFormMetadata {
            files: vec![file("anotherFile")],
            ..MultipartFormMetadata::default()
        })
        .unwrap_err();

    assert_eq!(error.status, HttpStatus::BadRequest);
    assert_eq!(error.message, "Unexpected field - anotherFile");
}

#[test]
fn upstream_platform_axum_any_files_interceptor_returns_metatype_with_intercept_shape() {
    // Upstream: packages/platform-express/test/multer/interceptors/any-files.interceptor.spec.ts
    // it("should return metatype with expected structure")
    let plan = MulterInterceptorPlan::any_files_interceptor(
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.upstream_name, "AnyFilesInterceptor");
    assert_eq!(plan.mode, MulterUploadMode::Any);
}

#[test]
fn upstream_platform_axum_any_files_interceptor_calls_any_with_expected_params() {
    // Upstream: packages/platform-express/test/multer/interceptors/any-files.interceptor.spec.ts
    // it("should call any() with expected params")
    let plan = MulterInterceptorPlan::any_files_interceptor(
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.mode, MulterUploadMode::Any);
    assert_eq!(
        plan.validate_form(&MultipartFormMetadata {
            files: vec![file("file"), file("anotherFile")],
            ..MultipartFormMetadata::default()
        }),
        Ok(())
    );
}

#[test]
fn upstream_platform_axum_any_files_interceptor_transforms_exception() {
    // Upstream: packages/platform-express/test/multer/interceptors/any-files.interceptor.spec.ts
    // it("should transform exception")
    let plan = MulterInterceptorPlan::any_files_interceptor(
        &default_multer_options(),
        &MulterOptions {
            file_filter: Some(nest::platform_axum::MulterFileFilterPolicy::ErrorFields(
                vec!["file".to_owned()],
            )),
            ..MulterOptions::default()
        },
    );
    let error = plan
        .validate_form(&MultipartFormMetadata {
            files: vec![file("file")],
            ..MultipartFormMetadata::default()
        })
        .unwrap_err();

    assert_eq!(error.status, HttpStatus::BadRequest);
    assert_eq!(error.message, "Unexpected field - file");
}

#[test]
fn upstream_platform_axum_no_files_interceptor_returns_metatype_with_intercept_shape() {
    // Upstream: packages/platform-express/test/multer/interceptors/no-files.inteceptor.spec.ts
    // it("should return metatype with expected structure")
    let plan = MulterInterceptorPlan::no_files_interceptor(
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.upstream_name, "NoFilesInterceptor");
    assert_eq!(plan.mode, MulterUploadMode::None);
}

#[test]
fn upstream_platform_axum_no_files_interceptor_calls_none_with_expected_params() {
    // Upstream: packages/platform-express/test/multer/interceptors/no-files.inteceptor.spec.ts
    // it("should call none() with expected params")
    let plan = MulterInterceptorPlan::no_files_interceptor(
        &default_multer_options(),
        &default_multer_options(),
    );

    assert_eq!(plan.mode, MulterUploadMode::None);
    assert_eq!(
        plan.validate_form(&MultipartFormMetadata::default()),
        Ok(())
    );
}

#[test]
fn upstream_platform_axum_no_files_interceptor_transforms_exception() {
    // Upstream: packages/platform-express/test/multer/interceptors/no-files.inteceptor.spec.ts
    // it("should transform exception")
    let plan = MulterInterceptorPlan::no_files_interceptor(
        &default_multer_options(),
        &default_multer_options(),
    );
    let error = plan
        .validate_form(&MultipartFormMetadata {
            files: vec![file("file")],
            ..MultipartFormMetadata::default()
        })
        .unwrap_err();

    assert_eq!(error.status, HttpStatus::BadRequest);
    assert_eq!(error.message, "Unexpected field - file");
}
