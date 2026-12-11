/// Rust errors do not capture backtraces implicitly. The supplied constructor
/// must not explicitly capture one; no process-global setting is changed.
pub fn withoutStackTrace<T>(create: impl FnOnce() -> T) -> T {
    create()
}
