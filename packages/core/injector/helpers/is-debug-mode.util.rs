pub fn isDebugMode() -> bool {
    debug_mode_for_value(std::env::var_os("NEST_DEBUG").as_deref())
}
pub(crate) fn debug_mode_for_value(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| !value.is_empty())
}
