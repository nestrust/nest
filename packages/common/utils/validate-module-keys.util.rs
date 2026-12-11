pub fn INVALID_MODULE_CONFIG_MESSAGE(key: &str) -> String {
    format!("Invalid property '{key}' passed into the @Module() decorator.")
}
pub fn validateModuleKeys<'a>(keys: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    for key in keys {
        if !matches!(key, "imports" | "exports" | "controllers" | "providers") {
            return Err(INVALID_MODULE_CONFIG_MESSAGE(key));
        }
    }
    Ok(())
}
