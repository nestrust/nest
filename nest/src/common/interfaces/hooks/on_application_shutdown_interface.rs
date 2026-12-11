//! Port path for upstream `packages/common/interfaces/hooks/on-application-shutdown.interface`.

pub trait OnApplicationShutdown {
    fn on_application_shutdown(&mut self) {}
}
