//! Port path for upstream `packages/common/interfaces/nest-application-context-options.interface`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestApplicationContextOptions {
    pub logger: Option<bool>,
    pub abort_on_error: Option<bool>,
    pub buffer_logs: bool,
    pub auto_flush_logs: bool,
    pub preview: bool,
    pub snapshot: bool,
}
