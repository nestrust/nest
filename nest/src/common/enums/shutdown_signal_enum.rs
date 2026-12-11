//! Source: nestjs-upstream/packages/common/enums/shutdown-signal.enum.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownSignal {
    Sigterm,
    Sigint,
    Sighup,
    Sigusr2,
}
