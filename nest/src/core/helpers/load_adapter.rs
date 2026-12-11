//! Source: nestjs-upstream/packages/core/helpers/load-adapter.ts.

pub fn missing_required_dependency_message(default_platform: &str, transport: &str) -> String {
    format!(
        "No driver ({transport}) has been selected. In order to take advantage of the default driver, please, ensure to install the \"{default_platform}\" package ($ npm install {default_platform})."
    )
}

/// Port of upstream `helpers/load-adapter.ts`.
///
/// The TypeScript version logs and calls `process.exit(1)` when loading fails;
/// this Rust analogue mirrors that process-level behavior.
pub fn load_adapter<T, E>(
    default_platform: &str,
    transport: &str,
    loader_fn: impl FnOnce() -> Result<T, E>,
) -> T {
    match loader_fn() {
        Ok(adapter) => adapter,
        Err(_) => {
            eprintln!(
                "{}",
                missing_required_dependency_message(default_platform, transport)
            );
            std::process::exit(1);
        }
    }
}
