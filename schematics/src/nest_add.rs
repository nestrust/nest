use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{GenerateOptions, GeneratedFile, Result, generate};

pub const NEST_ADD_SCHEMATIC: &str = "nest-add";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestAddOptions {
    pub collection: String,
    pub source_root: String,
    pub extra_flags: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NativeNestAddCollection {
    Axios,
    Bull,
    CacheManager,
    ClassTransformer,
    ClassValidator,
    Config,
    Cqrs,
    Elasticsearch,
    EventEmitter,
    Graphql,
    Jwt,
    MappedTypes,
    Microservices,
    Mongoose,
    Nest,
    Passport,
    PlatformAxum,
    PlatformActix,
    PlatformSocketIo,
    PlatformWs,
    Schedule,
    Sequelize,
    ServeStatic,
    Swagger,
    Terminus,
    Testing,
    Throttler,
    Websockets,
}

impl NativeNestAddCollection {
    pub fn from_collection(collection: &str) -> Option<Self> {
        match collection {
            "@nestjs/axios" | "@nestrs/axios" | "nestrs-axios" | "axios" => Some(Self::Axios),
            "@nestjs/bull" | "@nestrs/bull" | "nestrs-bull" | "bull" => Some(Self::Bull),
            "@nestjs/cache-manager"
            | "@nestrs/cache-manager"
            | "nestrs-cache-manager"
            | "cache-manager" => Some(Self::CacheManager),
            "@nestjs/class-transformer"
            | "@nestrs/class-transformer"
            | "nestrs-class-transformer"
            | "class-transformer" => Some(Self::ClassTransformer),
            "@nestjs/class-validator"
            | "@nestrs/class-validator"
            | "nestrs-class-validator"
            | "class-validator" => Some(Self::ClassValidator),
            "@nestjs/config" | "@nestrs/config" | "nestrs-config" | "config" => Some(Self::Config),
            "@nestjs/core" | "@nestjs/common" | "@nestrs/core" | "@nestrs/common" | "nest"
            | "nestrs" => Some(Self::Nest),
            "@nestjs/cqrs" | "@nestrs/cqrs" | "cqrs" => Some(Self::Cqrs),
            "@nestjs/elasticsearch"
            | "@nestrs/elasticsearch"
            | "nestrs-elasticsearch"
            | "elasticsearch" => Some(Self::Elasticsearch),
            "@nestjs/event-emitter"
            | "@nestrs/event-emitter"
            | "nestrs-event-emitter"
            | "event-emitter" => Some(Self::EventEmitter),
            "@nestjs/graphql" | "@nestrs/graphql" | "nestrs-graphql" | "graphql" => {
                Some(Self::Graphql)
            }
            "@nestjs/jwt" | "@nestrs/jwt" | "nestrs-jwt" | "jwt" => Some(Self::Jwt),
            "@nestjs/mapped-types"
            | "@nestrs/mapped-types"
            | "nestrs-mapped-types"
            | "mapped-types" => Some(Self::MappedTypes),
            "@nestjs/microservices" | "@nestrs/microservices" | "microservices" => {
                Some(Self::Microservices)
            }
            "@nestjs/mongoose" | "@nestrs/mongoose" | "nestrs-mongoose" | "mongoose" => {
                Some(Self::Mongoose)
            }
            "@nestjs/passport" | "@nestrs/passport" | "nestrs-passport" | "passport" => {
                Some(Self::Passport)
            }
            "@nestjs/platform-axum" | "@nestrs/platform-axum" | "platform-axum" | "axum" => {
                Some(Self::PlatformAxum)
            }
            "@nestjs/platform-actix" | "@nestrs/platform-actix" | "platform-actix" | "actix" => {
                Some(Self::PlatformActix)
            }
            "@nestjs/platform-socket.io"
            | "@nestrs/platform-socket.io"
            | "platform-socket.io"
            | "platform-socketio" => Some(Self::PlatformSocketIo),
            "@nestjs/platform-ws" | "@nestrs/platform-ws" | "platform-ws" => Some(Self::PlatformWs),
            "@nestjs/schedule" | "@nestrs/schedule" | "nestrs-schedule" | "schedule" => {
                Some(Self::Schedule)
            }
            "@nestjs/sequelize" | "@nestrs/sequelize" | "nestrs-sequelize" | "sequelize" => {
                Some(Self::Sequelize)
            }
            "@nestjs/serve-static"
            | "@nestrs/serve-static"
            | "nestrs-serve-static"
            | "serve-static" => Some(Self::ServeStatic),
            "@nestjs/swagger" | "@nestrs/swagger" | "nestrs-swagger" | "swagger" => {
                Some(Self::Swagger)
            }
            "@nestjs/terminus" | "@nestrs/terminus" | "nestrs-terminus" | "terminus" => {
                Some(Self::Terminus)
            }
            "@nestjs/testing" | "@nestrs/testing" | "testing" => Some(Self::Testing),
            "@nestjs/throttler" | "@nestrs/throttler" | "nestrs-throttler" | "throttler" => {
                Some(Self::Throttler)
            }
            "@nestjs/websockets" | "@nestrs/websockets" | "websockets" => Some(Self::Websockets),
            _ => None,
        }
    }

    pub const fn module_name(self) -> &'static str {
        match self {
            Self::Axios => "http",
            Self::Bull => "bull",
            Self::CacheManager => "cache",
            Self::ClassTransformer => "class_transformer",
            Self::ClassValidator => "class_validator",
            Self::Config => "config",
            Self::Cqrs => "cqrs",
            Self::Elasticsearch => "elasticsearch",
            Self::EventEmitter => "event_emitter",
            Self::Graphql => "graphql",
            Self::Jwt => "jwt",
            Self::MappedTypes => "mapped_types",
            Self::Microservices => "microservices",
            Self::Mongoose => "mongoose",
            Self::Nest => "nest",
            Self::Passport => "passport",
            Self::PlatformAxum => "platform_axum",
            Self::PlatformActix => "platform_actix",
            Self::PlatformSocketIo => "platform_socket_io",
            Self::PlatformWs => "platform_ws",
            Self::Schedule => "schedule",
            Self::Sequelize => "sequelize",
            Self::ServeStatic => "serve_static",
            Self::Swagger => "swagger",
            Self::Terminus => "terminus",
            Self::Testing => "testing",
            Self::Throttler => "throttler",
            Self::Websockets => "websockets",
        }
    }

    pub const fn module_struct(self) -> &'static str {
        match self {
            Self::Axios => "HttpModule",
            Self::Bull => "BullModule",
            Self::CacheManager => "CacheModule",
            Self::ClassTransformer => "ClassTransformerModule",
            Self::ClassValidator => "ClassValidatorModule",
            Self::Config => "ConfigModule",
            Self::Cqrs => "CqrsModule",
            Self::Elasticsearch => "ElasticsearchModule",
            Self::EventEmitter => "EventEmitterModule",
            Self::Graphql => "GraphQLModule",
            Self::Jwt => "JwtModule",
            Self::MappedTypes => "MappedTypesModule",
            Self::Microservices => "MicroservicesModule",
            Self::Mongoose => "MongooseModule",
            Self::Nest => "NestModule",
            Self::Passport => "PassportModule",
            Self::PlatformAxum => "PlatformAxumModule",
            Self::PlatformActix => "PlatformActixModule",
            Self::PlatformSocketIo => "PlatformSocketIoModule",
            Self::PlatformWs => "PlatformWsModule",
            Self::Schedule => "ScheduleModule",
            Self::Sequelize => "SequelizeModule",
            Self::ServeStatic => "ServeStaticModule",
            Self::Swagger => "SwaggerModule",
            Self::Terminus => "TerminusModule",
            Self::Testing => "TestingModule",
            Self::Throttler => "ThrottlerModule",
            Self::Websockets => "WebsocketsModule",
        }
    }

    pub const fn rust_module_name(self) -> &'static str {
        match self {
            Self::Axios => "http_module",
            Self::Bull => "bull_module",
            Self::CacheManager => "cache_module",
            Self::ClassTransformer => "class_transformer_module",
            Self::ClassValidator => "class_validator_module",
            Self::Config => "config_module",
            Self::Cqrs => "cqrs_module",
            Self::Elasticsearch => "elasticsearch_module",
            Self::EventEmitter => "event_emitter_module",
            Self::Graphql => "graphql_module",
            Self::Jwt => "jwt_module",
            Self::MappedTypes => "mapped_types_module",
            Self::Microservices => "microservices_module",
            Self::Mongoose => "mongoose_module",
            Self::Nest => "nest_module",
            Self::Passport => "passport_module",
            Self::PlatformAxum => "platform_axum_module",
            Self::PlatformActix => "platform_actix_module",
            Self::PlatformSocketIo => "platform_socket_io_module",
            Self::PlatformWs => "platform_ws_module",
            Self::Schedule => "schedule_module",
            Self::Sequelize => "sequelize_module",
            Self::ServeStatic => "serve_static_module",
            Self::Swagger => "swagger_module",
            Self::Terminus => "terminus_module",
            Self::Testing => "testing_module",
            Self::Throttler => "throttler_module",
            Self::Websockets => "websockets_module",
        }
    }

    pub const fn dependency_key(self) -> Option<&'static str> {
        match self {
            Self::Axios => Some("axios"),
            Self::Bull => Some("bull"),
            Self::CacheManager => Some("cache_manager"),
            Self::ClassTransformer => Some("class_transformer"),
            Self::ClassValidator => Some("class_validator"),
            Self::Config => Some("config"),
            Self::Cqrs => Some("cqrs"),
            Self::Elasticsearch => Some("elasticsearch_nest"),
            Self::EventEmitter => Some("event_emitter"),
            Self::Graphql => Some("graphql_nest"),
            Self::Jwt => Some("jwt"),
            Self::MappedTypes => Some("mapped_types"),
            Self::Mongoose => Some("mongoose_nest"),
            Self::Passport => Some("passport"),
            Self::Schedule => Some("schedule"),
            Self::Sequelize => Some("sequelize"),
            Self::ServeStatic => Some("serve_static"),
            Self::Swagger => Some("swagger"),
            Self::Terminus => Some("terminus"),
            Self::Throttler => Some("throttler"),
            Self::Microservices
            | Self::Nest
            | Self::PlatformAxum
            | Self::PlatformActix
            | Self::PlatformSocketIo
            | Self::PlatformWs
            | Self::Testing
            | Self::Websockets => Some("nest"),
        }
    }

    pub const fn dependency_line(self) -> Option<&'static str> {
        match self {
            Self::Axios => Some("axios = { package = \"nestrs-axios\", version = \"0.2.1\" }"),
            Self::Bull => Some("bull = { package = \"nestrs-bull\", version = \"0.1.0\" }"),
            Self::CacheManager => {
                Some("cache_manager = { package = \"nestrs-cache-manager\", version = \"0.1.0\" }")
            }
            Self::ClassTransformer => Some(
                "class_transformer = { package = \"nestrs-class-transformer\", version = \"0.1.0\" }",
            ),
            Self::ClassValidator => Some(
                "class_validator = { package = \"nestrs-class-validator\", version = \"0.1.0\" }",
            ),
            Self::Config => Some("config = { package = \"nestrs-config\", version = \"0.2.1\" }"),
            Self::Cqrs => Some("cqrs = { package = \"nestrs-cqrs-rs\", version = \"0.2.0\" }"),
            Self::Elasticsearch => Some(
                "elasticsearch_nest = { package = \"nestrs-elasticsearch\", version = \"0.1.0\" }",
            ),
            Self::EventEmitter => {
                Some("event_emitter = { package = \"nestrs-event-emitter\", version = \"0.1.0\" }")
            }
            Self::Graphql => {
                Some("graphql_nest = { package = \"nestrs-graphql-rs\", version = \"0.1.0\" }")
            }
            Self::Jwt => Some("jwt = { package = \"nestrs-jwt\", version = \"0.2.1\" }"),
            Self::MappedTypes => {
                Some("mapped_types = { package = \"nestrs-mapped-types\", version = \"0.1.0\" }")
            }
            Self::Mongoose => {
                Some("mongoose_nest = { package = \"nestrs-mongoose\", version = \"0.1.0\" }")
            }
            Self::Passport => {
                Some("passport = { package = \"nestrs-passport\", version = \"0.2.1\" }")
            }
            Self::Schedule => {
                Some("schedule = { package = \"nestrs-schedule\", version = \"0.1.0\" }")
            }
            Self::Sequelize => {
                Some("sequelize = { package = \"nestrs-sequelize\", version = \"0.1.2\" }")
            }
            Self::ServeStatic => {
                Some("serve_static = { package = \"nestrs-serve-static\", version = \"0.1.0\" }")
            }
            Self::Swagger => {
                Some("swagger = { package = \"nestrs-swagger\", version = \"0.2.1\" }")
            }
            Self::Terminus => {
                Some("terminus = { package = \"nestrs-terminus\", version = \"0.1.0\" }")
            }
            Self::Throttler => {
                Some("throttler = { package = \"nestrs-throttler\", version = \"0.1.0\" }")
            }
            Self::Microservices => Some(
                "nest_microservices = { package = \"nestrs-nest-microservices\", version = \"0.1.0\" }",
            ),
            Self::Nest => Some("nest_core = { package = \"nestrs-nest\", version = \"0.2.1\" }"),
            Self::PlatformAxum => Some("axum = \"0.8\""),
            Self::PlatformActix => Some("actix-web = \"4\""),
            Self::PlatformSocketIo => Some(
                "nest_platform_socket_io = { package = \"nestrs-platform-socket-io\", version = \"0.1.0\" }",
            ),
            Self::PlatformWs => {
                Some("nest_platform_ws = { package = \"nestrs-platform-ws\", version = \"0.1.0\" }")
            }
            Self::Testing => {
                Some("nest_testing = { package = \"nestrs-testing\", version = \"0.1.0\" }")
            }
            Self::Websockets => {
                Some("nest_websockets = { package = \"nestrs-websockets\", version = \"0.1.0\" }")
            }
        }
    }

    pub const fn generates_import_module(self) -> bool {
        matches!(
            self,
            Self::Axios
                | Self::Bull
                | Self::CacheManager
                | Self::Config
                | Self::Cqrs
                | Self::Elasticsearch
                | Self::EventEmitter
                | Self::Graphql
                | Self::Jwt
                | Self::Microservices
                | Self::Mongoose
                | Self::Passport
                | Self::Schedule
                | Self::Sequelize
                | Self::ServeStatic
                | Self::Terminus
                | Self::Throttler
        )
    }

    pub const fn runtime_crate(self) -> Option<&'static str> {
        match self {
            Self::Axios => Some("axios"),
            Self::Bull => Some("bull"),
            Self::CacheManager => Some("cache_manager"),
            Self::Elasticsearch => Some("elasticsearch_nest"),
            Self::EventEmitter => Some("event_emitter"),
            Self::Graphql => Some("graphql_nest"),
            Self::Jwt => Some("jwt"),
            Self::Mongoose => Some("mongoose_nest"),
            Self::Passport => Some("passport"),
            Self::Schedule => Some("schedule"),
            Self::Sequelize => Some("sequelize"),
            Self::ServeStatic => Some("serve_static"),
            Self::Terminus => Some("terminus"),
            Self::Throttler => Some("throttler"),
            _ => None,
        }
    }
}

pub fn has_native_nest_add(collection: &str) -> bool {
    NativeNestAddCollection::from_collection(collection).is_some()
}

pub fn unsupported_native_nest_add_reason(collection: &str) -> Option<&'static str> {
    let _ = collection;
    None
}

pub fn generate_nest_add(
    options: NestAddOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    let collection =
        NativeNestAddCollection::from_collection(&options.collection).ok_or_else(|| {
            format!(
                "collection '{}' does not have a Rust-native {NEST_ADD_SCHEMATIC} handler",
                options.collection
            )
        })?;

    let mut files = if collection.generates_import_module() {
        let mut files = generate(
            GenerateOptions {
                schematic: "module".to_string(),
                name: collection.module_name().to_string(),
                path: Some(options.source_root.clone().into()),
                language: "rs".to_string(),
                spec: false,
                flat: false,
                spec_file_suffix: "spec".to_string(),
                extra: Default::default(),
            },
            output_root,
        )?;
        replace_module_with_runtime_facade(&mut files, collection);
        files
    } else {
        Vec::new()
    };

    files.extend(generate_project_mutations(
        collection,
        &options.source_root,
        output_root,
    )?);
    Ok(files)
}

fn replace_module_with_runtime_facade(
    files: &mut [GeneratedFile],
    collection: NativeNestAddCollection,
) {
    let module_path =
        Path::new(collection.module_name()).join(format!("{}.rs", collection.rust_module_name()));
    for file in files {
        if file.path.ends_with(&module_path) {
            file.contents = render_runtime_facade(collection);
        }
    }
}

fn render_runtime_facade(collection: NativeNestAddCollection) -> String {
    match collection {
        NativeNestAddCollection::Config => r#"pub use config::{
    ConfigFactoryRegistration, ConfigModuleError, ConfigModuleOptions, ConfigService,
    ModuleDefinition,
};

pub struct ConfigModule;

impl ConfigModule {
    pub const fn name() -> &'static str {
        "ConfigModule"
    }

    pub fn for_root(
        options: ConfigModuleOptions,
    ) -> Result<(ModuleDefinition, std::sync::Arc<ConfigService>), ConfigModuleError> {
        config::ConfigModule::for_root(options)
    }
}
"#
        .to_string(),
        NativeNestAddCollection::Cqrs => r#"pub use cqrs::{
    CqrsModule as RuntimeCqrsModule, CqrsModuleAsyncOptions, CqrsModuleOptions,
};

pub struct CqrsModule;

impl CqrsModule {
    pub const fn name() -> &'static str {
        cqrs::CqrsModule::name()
    }

    pub fn new() -> RuntimeCqrsModule {
        cqrs::CqrsModule::new()
    }

    pub fn for_root(options: CqrsModuleOptions) -> RuntimeCqrsModule {
        cqrs::CqrsModule::for_root(options)
    }

    pub fn for_root_async(
        options: CqrsModuleAsyncOptions,
    ) -> Result<RuntimeCqrsModule, &'static str> {
        cqrs::CqrsModule::for_root_async(options)
    }
}
"#
        .to_string(),
        NativeNestAddCollection::Microservices => r#"pub use nest_microservices::{ClientOptions, ClientProxyFactory, ClientTCP, ClientTcpOptions};

pub struct MicroservicesModule;

impl MicroservicesModule {
    pub const fn name() -> &'static str {
        "MicroservicesModule"
    }

    pub fn register_default_tcp_client() -> ClientTCP {
        ClientTCP::new(([127, 0, 0, 1], 3000).into(), ClientTcpOptions::default())
    }
}
"#
        .to_string(),
        NativeNestAddCollection::Axios
        | NativeNestAddCollection::Bull
        | NativeNestAddCollection::CacheManager
        | NativeNestAddCollection::Elasticsearch
        | NativeNestAddCollection::EventEmitter
        | NativeNestAddCollection::Graphql
        | NativeNestAddCollection::Jwt
        | NativeNestAddCollection::Mongoose
        | NativeNestAddCollection::Passport
        | NativeNestAddCollection::Schedule
        | NativeNestAddCollection::Sequelize
        | NativeNestAddCollection::ServeStatic
        | NativeNestAddCollection::Terminus
        | NativeNestAddCollection::Throttler => {
            let runtime_crate = collection.runtime_crate().expect("runtime crate");
            let module_struct = collection.module_struct();
            format!(
                r#"pub mod runtime {{
    pub use {runtime_crate}::*;
}}

pub struct {module_struct};

impl {module_struct} {{
    pub const fn name() -> &'static str {{
        "{module_struct}"
    }}
}}
"#
            )
        }
        NativeNestAddCollection::Nest
        | NativeNestAddCollection::PlatformAxum
        | NativeNestAddCollection::PlatformActix
        | NativeNestAddCollection::PlatformSocketIo
        | NativeNestAddCollection::PlatformWs
        | NativeNestAddCollection::Swagger
        | NativeNestAddCollection::MappedTypes
        | NativeNestAddCollection::ClassValidator
        | NativeNestAddCollection::ClassTransformer
        | NativeNestAddCollection::Testing
        | NativeNestAddCollection::Websockets => unreachable!(
            "dependency-only native add collections do not render runtime facade modules"
        ),
    }
}

const APP_MODULE_BEGIN: &str = "// nestrs nest-add imports begin";
const APP_MODULE_END: &str = "// nestrs nest-add imports end";

fn generate_project_mutations(
    collection: NativeNestAddCollection,
    source_root: &str,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    let mut files = Vec::new();
    let source_root = PathBuf::from(source_root);
    if collection.generates_import_module() {
        let app_module_path = output_root.join(&source_root).join("app_module.rs");
        let app_module_source =
            read_to_string_or_default(&app_module_path, "pub struct AppModule;\n")?;
        let updated_app_module = update_app_module(&app_module_source, collection);
        files.push(GeneratedFile {
            path: app_module_path,
            contents: updated_app_module,
        });
    }

    let cargo_toml_path = resolve_cargo_toml_path(output_root, &source_root);
    let cargo_source =
        read_to_string_or_default(&cargo_toml_path, "[package]\n\n[dependencies]\n")?;
    if collection.dependency_key().is_some() {
        let updated_cargo = add_dependency(&cargo_source, collection, &cargo_toml_path);
        files.push(GeneratedFile {
            path: cargo_toml_path,
            contents: updated_cargo,
        });
    }

    Ok(files)
}

fn update_app_module(source: &str, collection: NativeNestAddCollection) -> String {
    let mut imports = existing_native_imports(source);
    imports.insert(collection);
    let clean_source = remove_app_module_block(source);
    let clean_source = clean_source.trim_end();
    let block = render_app_module_block(&imports);
    if clean_source.is_empty() {
        format!("pub struct AppModule;\n\n{block}")
    } else {
        format!("{clean_source}\n\n{block}")
    }
}

fn existing_native_imports(source: &str) -> BTreeSet<NativeNestAddCollection> {
    let mut imports = BTreeSet::new();
    for collection in [
        NativeNestAddCollection::Axios,
        NativeNestAddCollection::Bull,
        NativeNestAddCollection::CacheManager,
        NativeNestAddCollection::Config,
        NativeNestAddCollection::Cqrs,
        NativeNestAddCollection::Elasticsearch,
        NativeNestAddCollection::EventEmitter,
        NativeNestAddCollection::Graphql,
        NativeNestAddCollection::Jwt,
        NativeNestAddCollection::Microservices,
        NativeNestAddCollection::Mongoose,
        NativeNestAddCollection::Passport,
        NativeNestAddCollection::Schedule,
        NativeNestAddCollection::Sequelize,
        NativeNestAddCollection::ServeStatic,
        NativeNestAddCollection::Terminus,
        NativeNestAddCollection::Throttler,
    ] {
        if source.contains(&format!(
            "#[path = \"{}/{}.rs\"]",
            collection.module_name(),
            collection.rust_module_name()
        )) || source.contains(&format!("{}::name()", collection.module_struct()))
        {
            imports.insert(collection);
        }
    }
    imports
}

fn remove_app_module_block(source: &str) -> String {
    let Some(begin) = source.find(APP_MODULE_BEGIN) else {
        return source.to_string();
    };
    let Some(end) = source[begin..].find(APP_MODULE_END) else {
        return source.to_string();
    };
    let end = begin + end + APP_MODULE_END.len();
    let mut updated = String::new();
    updated.push_str(source[..begin].trim_end());
    updated.push_str(source[end..].trim_start_matches(['\r', '\n']));
    updated
}

fn render_app_module_block(imports: &BTreeSet<NativeNestAddCollection>) -> String {
    let mut block = String::new();
    block.push_str(APP_MODULE_BEGIN);
    block.push('\n');
    for collection in imports {
        block.push_str(&format!(
            "#[path = \"{}/{}.rs\"]\npub mod {};\nuse self::{}::{};\n",
            collection.module_name(),
            collection.rust_module_name(),
            collection.rust_module_name(),
            collection.rust_module_name(),
            collection.module_struct()
        ));
    }
    block.push_str("\nimpl AppModule {\n");
    block.push_str("    pub fn imports() -> Vec<&'static str> {\n");
    block.push_str("        vec![\n");
    for collection in imports {
        block.push_str(&format!(
            "            {}::name(),\n",
            collection.module_struct()
        ));
    }
    block.push_str("        ]\n");
    block.push_str("    }\n");
    block.push_str("}\n");
    block.push_str(APP_MODULE_END);
    block.push('\n');
    block
}

fn resolve_cargo_toml_path(output_root: &Path, source_root: &Path) -> PathBuf {
    let mut dir = output_root.join(source_root);
    loop {
        let candidate = dir.join("Cargo.toml");
        if candidate.exists() {
            return candidate;
        }
        if dir == output_root {
            return output_root.join("Cargo.toml");
        }
        if !dir.pop() {
            return output_root.join("Cargo.toml");
        }
    }
}

fn add_dependency(
    source: &str,
    collection: NativeNestAddCollection,
    _cargo_toml_path: &Path,
) -> String {
    let Some(dependency_key) = collection.dependency_key() else {
        return ensure_trailing_newline(source);
    };
    let Some(line) = collection.dependency_line() else {
        return ensure_trailing_newline(source);
    };

    if dependency_exists(source, dependency_key) {
        return ensure_trailing_newline(source);
    }

    let line = line.to_string();
    let mut lines = source.lines().map(str::to_string).collect::<Vec<_>>();
    let Some(dependencies_index) = lines
        .iter()
        .position(|line| line.trim() == "[dependencies]")
    else {
        let mut updated = source.trim_end().to_string();
        if !updated.is_empty() {
            updated.push_str("\n\n");
        }
        updated.push_str("[dependencies]\n");
        updated.push_str(&line);
        updated.push('\n');
        return updated;
    };

    let insert_at = ((dependencies_index + 1)..lines.len())
        .find(|index| lines[*index].trim_start().starts_with('['))
        .unwrap_or(lines.len());
    lines.insert(insert_at, line);
    let mut updated = lines.join("\n");
    updated.push('\n');
    updated
}

fn dependency_exists(source: &str, key: &str) -> bool {
    let mut in_dependencies = false;
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_dependencies = trimmed == "[dependencies]";
            continue;
        }
        if in_dependencies {
            if let Some(rest) = trimmed.strip_prefix(key) {
                if rest.trim_start().starts_with('=') {
                    return true;
                }
            }
        }
    }
    false
}

fn read_to_string_or_default(path: &Path, default: &str) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(source) => Ok(source),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(default.to_string()),
        Err(error) => Err(format!("failed to read {}: {error}", path.display()).into()),
    }
}

fn ensure_trailing_newline(source: &str) -> String {
    if source.ends_with('\n') {
        source.to_string()
    } else {
        format!("{source}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(test_name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("nestrs-nest-add-{test_name}-{nanos}"))
    }

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("schematics crate should live in workspace")
            .to_path_buf()
    }

    fn patch_manifest_to_local_runtime_paths(root: &Path, workspace: &Path) {
        let manifest_path = root.join("Cargo.toml");
        let manifest = std::fs::read_to_string(&manifest_path).expect("manifest should be read");
        let workspace_path = |crate_name: &str| {
            workspace
                .join(crate_name)
                .to_string_lossy()
                .replace('\\', "/")
        };
        let manifest = manifest
            .replace(
                "config = { package = \"nestrs-config\", version = \"0.2.1\" }",
                &format!(
                    "config = {{ package = \"nestrs-config\", path = \"{}\" }}",
                    workspace_path("nest-rust-core/packages/config")
                ),
            )
            .replace(
                "cqrs = { package = \"nestrs-cqrs-rs\", version = \"0.2.0\" }",
                &format!("cqrs = {{ package = \"nestrs-cqrs-rs\", path = \"{}\" }}", workspace_path("cqrs")),
            )
            .replace(
                "nest_microservices = { package = \"nestrs-nest-microservices\", version = \"0.1.0\" }",
                &format!("nest_microservices = {{ package = \"nestrs-nest-microservices\", path = \"{}\" }}",
                    workspace_path("nest-rust-core/packages/microservices")),
            );
        std::fs::write(manifest_path, manifest).expect("manifest should be patched for smoke");
    }

    fn cargo_check(root: &Path) {
        let output = Command::new("cargo")
            .arg("check")
            .arg("--offline")
            .arg("--manifest-path")
            .arg(root.join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", root.join("target"))
            .output()
            .expect("cargo check should run");

        assert!(
            output.status.success(),
            "cargo check failed\nstatus: {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn generates_native_config_module_from_source_root() {
        let root = temp_root("config");
        let files = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/config".to_string(),
                source_root: "apps/api/src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("config native add should generate");

        assert!(files.iter().any(|file| {
            file.path
                .ends_with(Path::new("apps/api/src/config/config_module.rs"))
        }));
        assert!(
            files
                .iter()
                .any(|file| file.contents.contains("config::ConfigModule::for_root"))
        );
    }

    #[test]
    fn accepts_upstream_package_specific_flags_for_native_handlers() {
        let files = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/cqrs".to_string(),
                source_root: "src".to_string(),
                extra_flags: vec!["--unknown=true".to_string()],
            },
            &temp_root("flags"),
        )
        .expect("native add should accept upstream package-specific flags");

        assert!(files.iter().any(|file| {
            file.path.ends_with(Path::new("src/cqrs/cqrs_module.rs"))
                && file.contents.contains("pub struct CqrsModule")
        }));
    }

    #[test]
    fn updates_generated_project_app_module_and_cargo_toml() {
        let root = temp_root("project-mutation");
        std::fs::create_dir_all(root.join("src")).expect("src should be created");
        std::fs::write(root.join("src/app_module.rs"), "pub struct AppModule;\n")
            .expect("app module should be written");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
        )
        .expect("cargo toml should be written");

        let files = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/config".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("config native add should mutate project files");

        let app_module = files
            .iter()
            .find(|file| file.path.ends_with(Path::new("src/app_module.rs")))
            .expect("app module mutation should be generated");
        assert!(
            app_module
                .contents
                .contains("#[path = \"config/config_module.rs\"]")
        );
        assert!(app_module.contents.contains("pub mod config_module;"));
        assert!(app_module.contents.contains("ConfigModule::name()"));

        let cargo_toml = files
            .iter()
            .find(|file| file.path.ends_with(Path::new("Cargo.toml")))
            .expect("cargo mutation should be generated");
        assert!(
            cargo_toml
                .contents
                .contains("config = { package = \"nestrs-config\", version = \"0.2.1\" }")
        );
    }

    #[test]
    fn generates_native_microservices_runtime_facade_and_dependency() {
        let root = temp_root("microservices");
        std::fs::create_dir_all(root.join("src")).expect("src should be created");
        std::fs::write(root.join("src/app_module.rs"), "pub struct AppModule;\n")
            .expect("app module should be written");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
        )
        .expect("cargo toml should be written");

        let files = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/microservices".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("microservices native add should generate");

        let module = files
            .iter()
            .find(|file| {
                file.path
                    .ends_with(Path::new("src/microservices/microservices_module.rs"))
            })
            .expect("microservices module should be generated");
        assert!(module.contents.contains("nest_microservices::{"));
        assert!(module.contents.contains("register_default_tcp_client"));

        let app_module = files
            .iter()
            .find(|file| file.path.ends_with(Path::new("src/app_module.rs")))
            .expect("app module mutation should be generated");
        assert!(
            app_module
                .contents
                .contains("#[path = \"microservices/microservices_module.rs\"]")
        );
        assert!(app_module.contents.contains("MicroservicesModule::name()"));

        let cargo_toml = files
            .iter()
            .find(|file| file.path.ends_with(Path::new("Cargo.toml")))
            .expect("cargo mutation should be generated");
        assert!(cargo_toml.contents.contains("nestrs-nest-microservices"));
    }

    #[test]
    fn project_mutations_are_idempotent_and_preserve_existing_native_imports() {
        let root = temp_root("idempotent");
        std::fs::create_dir_all(root.join("src")).expect("src should be created");
        std::fs::write(root.join("src/app_module.rs"), "pub struct AppModule;\n")
            .expect("app module should be written");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
        )
        .expect("cargo toml should be written");

        let first = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/config".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("first add should generate");
        crate::write_generated_files(&first).expect("first add should write files");

        let second = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/config".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("second add should generate");
        let second_app_module = second
            .iter()
            .find(|file| file.path.ends_with(Path::new("src/app_module.rs")))
            .expect("app module mutation should be generated");
        let second_cargo = second
            .iter()
            .find(|file| file.path.ends_with(Path::new("Cargo.toml")))
            .expect("cargo mutation should be generated");

        assert_eq!(
            second_app_module
                .contents
                .matches("ConfigModule::name()")
                .count(),
            1
        );
        assert_eq!(
            second_cargo
                .contents
                .matches("config = { package = \"nestrs-config\", version = \"0.2.1\" }")
                .count(),
            1
        );

        crate::write_generated_files(&second).expect("second add should write files");
        let cqrs = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/cqrs".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("cqrs add should generate");
        let app_module = cqrs
            .iter()
            .find(|file| file.path.ends_with(Path::new("src/app_module.rs")))
            .expect("app module mutation should be generated");
        assert!(app_module.contents.contains("ConfigModule::name()"));
        assert!(app_module.contents.contains("CqrsModule::name()"));
    }

    #[test]
    fn generated_native_add_modules_compile_with_local_runtime_crates() {
        let root = temp_root("compile");
        let workspace = workspace_root();
        std::fs::create_dir_all(root.join("src")).expect("src should be created");
        std::fs::write(root.join("src/lib.rs"), "pub mod app_module;\n")
            .expect("lib should be written");
        std::fs::write(
            root.join("src/app_module.rs"),
            "pub struct AppModule;\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn native_imports_are_visible() {\n        assert!(AppModule::imports().contains(&\"ConfigModule\"));\n        assert!(AppModule::imports().contains(&\"CqrsModule\"));\n        assert!(AppModule::imports().contains(&\"MicroservicesModule\"));\n    }\n}\n",
        )
        .expect("app module should be written");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"native-add-compile\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
        )
        .expect("Cargo.toml should be written");
        std::fs::copy(workspace.join("Cargo.lock"), root.join("Cargo.lock"))
            .expect("workspace lock should seed offline smoke check");

        let config = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/config".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("config native add should generate");
        crate::write_generated_files(&config).expect("config files should be written");

        let cqrs = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/cqrs".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("cqrs native add should generate");
        crate::write_generated_files(&cqrs).expect("cqrs files should be written");

        let microservices = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/microservices".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("microservices native add should generate");
        crate::write_generated_files(&microservices)
            .expect("microservices files should be written");

        patch_manifest_to_local_runtime_paths(&root, &workspace);
        cargo_check(&root);
    }

    #[test]
    fn dependency_only_native_add_packages_update_cargo_without_fake_modules() {
        let root = temp_root("dependency-only");
        std::fs::create_dir_all(root.join("src")).expect("src should be created");
        std::fs::write(root.join("src/app_module.rs"), "pub struct AppModule;\n")
            .expect("app module should be written");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
        )
        .expect("Cargo.toml should be written");

        let files = generate_nest_add(
            NestAddOptions {
                collection: "@nestrs/websockets".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("websockets native add should update dependencies");

        assert_eq!(files.len(), 1);
        let cargo_toml = files
            .iter()
            .find(|file| file.path.ends_with(Path::new("Cargo.toml")))
            .expect("cargo mutation should be generated");
        assert!(cargo_toml.contents.contains("nestrs-websockets"));
        assert!(!files.iter().any(|file| {
            file.path
                .ends_with(Path::new("src/websockets/websockets_module.rs"))
        }));
    }

    #[test]
    fn converted_ecosystem_collections_are_native_dependencies() {
        let root = temp_root("converted-package");
        std::fs::create_dir_all(root.join("src")).expect("src should be created");
        std::fs::write(root.join("src/app_module.rs"), "pub struct AppModule;\n")
            .expect("app module should be written");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
        )
        .expect("cargo toml should be written");

        let files = generate_nest_add(
            NestAddOptions {
                collection: "@nestjs/swagger".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("swagger native add should update dependencies");

        assert!(has_native_nest_add("@nestjs/swagger"));
        assert_eq!(unsupported_native_nest_add_reason("@nestrs/swagger"), None);
        assert_eq!(files.len(), 1);
        assert!(
            files[0]
                .contents
                .contains("swagger = { package = \"nestrs-swagger\", version = \"0.2.1\" }")
        );
    }

    #[test]
    fn converted_module_collections_generate_runtime_facades() {
        let root = temp_root("converted-module-package");
        std::fs::create_dir_all(root.join("src")).expect("src should be created");
        std::fs::write(root.join("src/app_module.rs"), "pub struct AppModule;\n")
            .expect("app module should be written");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
        )
        .expect("cargo toml should be written");

        let files = generate_nest_add(
            NestAddOptions {
                collection: "@nestjs/schedule".to_string(),
                source_root: "src".to_string(),
                extra_flags: Vec::new(),
            },
            &root,
        )
        .expect("schedule native add should generate");

        assert!(files.iter().any(|file| {
            file.path
                .ends_with(Path::new("src/schedule/schedule_module.rs"))
                && file.contents.contains("pub use schedule::*;")
                && file.contents.contains("pub struct ScheduleModule")
        }));
        assert!(files.iter().any(|file| {
            file.path.ends_with(Path::new("src/app_module.rs"))
                && file.contents.contains("ScheduleModule::name()")
        }));
        assert!(files.iter().any(|file| {
            file.path.ends_with(Path::new("Cargo.toml"))
                && file
                    .contents
                    .contains("schedule = { package = \"nestrs-schedule\", version = \"0.1.0\" }")
        }));
    }
}
