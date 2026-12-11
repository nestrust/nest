use schematics::{DEFAULT_LANGUAGE, DEFAULT_SPEC_FILE_SUFFIX, GenerateOptions, generate};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn opts(schematic: &str, name: &str) -> GenerateOptions {
    GenerateOptions {
        schematic: schematic.to_string(),
        name: name.to_string(),
        path: Some(PathBuf::from("src/common")),
        language: DEFAULT_LANGUAGE.to_string(),
        spec: false,
        flat: false,
        spec_file_suffix: DEFAULT_SPEC_FILE_SUFFIX.to_string(),
        extra: BTreeMap::new(),
    }
}

#[test]
fn simple_schematics_emit_rust_files() {
    let cases = [
        ("class", "audit-log", "audit_log.rs", "pub struct AuditLog"),
        ("decorator", "roles", "roles_decorator.rs", "roles_metadata"),
        (
            "filter",
            "http-exception",
            "http_exception_filter.rs",
            "HttpExceptionFilter",
        ),
        ("gateway", "events", "events_gateway.rs", "EventsGateway"),
        ("guard", "auth", "auth_guard.rs", "AuthGuard"),
        (
            "interceptor",
            "logging",
            "logging_interceptor.rs",
            "LoggingInterceptor",
        ),
        (
            "interface",
            "user-profile",
            "user_profile_interface.rs",
            "trait UserProfile",
        ),
        (
            "middleware",
            "logger",
            "logger_middleware.rs",
            "LoggerMiddleware",
        ),
        ("pipe", "parse-int", "parse_int_pipe.rs", "ParseIntPipe"),
        ("provider", "cache-store", "cache_store.rs", "CacheStore"),
        ("resolver", "users", "users_resolver.rs", "UsersResolver"),
    ];

    for (schematic, name, filename, marker) in cases {
        let root = std::env::temp_dir().join(format!("nestrs-{schematic}-rs"));
        let files = generate(opts(schematic, name), &root).unwrap();
        let generated = files
            .iter()
            .find(|file| {
                file.path
                    .to_string_lossy()
                    .replace('\\', "/")
                    .ends_with(filename)
            })
            .unwrap_or_else(|| panic!("missing {filename} for {schematic}"));
        assert!(
            generated.contents.contains(marker),
            "{schematic} output should contain {marker}"
        );
    }
}
