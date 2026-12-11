pub fn isColorAllowed() -> bool {
    std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
}
pub fn colorIfAllowed(text: &str, code: u8) -> String {
    if isColorAllowed() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}
pub fn yellow(text: &str) -> String {
    colorIfAllowed(text, 33)
}
